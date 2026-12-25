// Native macOS AppKit bridge for OxideNES (manual retain/release, no ARC).

#import <Cocoa/Cocoa.h>
#import <CoreServices/CoreServices.h>
#import <GameController/GameController.h>
#import <MetalKit/MetalKit.h>
#import <QuartzCore/QuartzCore.h>
#include <limits.h>
#include <mach-o/dyld.h>
#include <objc/runtime.h>
#include <pthread.h>
#include <pthread/qos.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum {
    OXIDE_QUEUE_CAP = 64,
};

enum {
    OXIDE_ACTION_OPEN_ROM = 1,
    OXIDE_ACTION_OPEN_FOLDER = 2,
    OXIDE_ACTION_PLAY_OXIDE_RUNNER = 3,
    OXIDE_ACTION_OPEN_ROM_SHELF = 4,
    OXIDE_ACTION_CLOSE_TO_METAOS = 5,
    OXIDE_ACTION_TOGGLE_PAUSE = 6,
    OXIDE_ACTION_RESET_CARTRIDGE = 7,
    OXIDE_ACTION_SAVE_SCREENSHOT = 8,
    OXIDE_ACTION_OPEN_SETTINGS = 9,
    OXIDE_ACTION_TOGGLE_FULLSCREEN = 10,
    OXIDE_ACTION_QUIT_APP = 11,
    OXIDE_ACTION_TOGGLE_HELP = 12,
    OXIDE_ACTION_SCAN_LIBRARY = 13,
    OXIDE_ACTION_REVEAL_LIBRARY = 14,
    OXIDE_ACTION_QUICK_SAVE_STATE = 15,
    OXIDE_ACTION_QUICK_LOAD_STATE = 16,
    OXIDE_ACTION_PLAY_OXIDE_3D = 17,
    OXIDE_ACTION_TOGGLE_TV_POWER = 18,
    OXIDE_ACTION_APP_DEACTIVATED = 19,
};

static pthread_mutex_t g_queue_mutex = PTHREAD_MUTEX_INITIALIZER;
static int g_action_queue[OXIDE_QUEUE_CAP];
static size_t g_action_head = 0;
static size_t g_action_tail = 0;
static size_t g_action_count = 0;

static char *g_path_queue[OXIDE_QUEUE_CAP];
static size_t g_path_head = 0;
static size_t g_path_tail = 0;
static size_t g_path_count = 0;

static bool g_initialized = false;
static id g_activity_token = nil;
static id g_menu_target = nil;
static int g_pending_native_events = 0;
static NSMutableArray<GCController *> *g_gc_controllers = nil;
static int g_has_gc_controllers = 0;
static int g_app_is_active = 0;

static void push_menu_action(int action) {
    if (action <= 0) {
        return;
    }
    pthread_mutex_lock(&g_queue_mutex);
    if (g_action_count < OXIDE_QUEUE_CAP) {
        g_action_queue[g_action_tail] = action;
        g_action_tail = (g_action_tail + 1) % OXIDE_QUEUE_CAP;
        g_action_count += 1;
        __atomic_fetch_add(&g_pending_native_events, 1, __ATOMIC_RELEASE);
    }
    pthread_mutex_unlock(&g_queue_mutex);
}

static void push_open_path(const char *utf8_path) {
    if (!utf8_path || utf8_path[0] == '\0') {
        return;
    }
    char *copy = strdup(utf8_path);
    if (!copy) {
        return;
    }
    pthread_mutex_lock(&g_queue_mutex);
    if (g_path_count < OXIDE_QUEUE_CAP) {
        g_path_queue[g_path_tail] = copy;
        g_path_tail = (g_path_tail + 1) % OXIDE_QUEUE_CAP;
        g_path_count += 1;
        __atomic_fetch_add(&g_pending_native_events, 1, __ATOMIC_RELEASE);
    } else {
        free(copy);
    }
    pthread_mutex_unlock(&g_queue_mutex);
}

static bool is_supported_drop_url(NSURL *url) {
    if (!url || ![url isFileURL]) {
        return false;
    }
    NSString *path = [url path];
    if (!path || [path length] == 0) {
        return false;
    }
    BOOL isDir = NO;
    if ([[NSFileManager defaultManager] fileExistsAtPath:path isDirectory:&isDir] && isDir) {
        return true;
    }
    NSString *ext = [[path pathExtension] lowercaseString];
    return [ext isEqualToString:@"nes"]
        || [ext isEqualToString:@"zip"]
        || [[path lowercaseString] hasSuffix:@".nes.link"];
}

static NSDragOperation oxidenes_dragging_entered(id self, SEL _cmd, id<NSDraggingInfo> sender) {
    (void)self;
    (void)_cmd;
    @autoreleasepool {
        NSPasteboard *pb = [sender draggingPasteboard];
        NSDictionary *opts = @{ NSPasteboardURLReadingFileURLsOnlyKey : @YES };
        NSArray<NSURL *> *urls = [pb readObjectsForClasses:@[ [NSURL class] ] options:opts];
        for (NSURL *url in urls) {
            if (is_supported_drop_url(url)) {
                return NSDragOperationCopy;
            }
        }
        return NSDragOperationNone;
    }
}

static BOOL oxidenes_perform_drag_operation(id self, SEL _cmd, id<NSDraggingInfo> sender) {
    (void)self;
    (void)_cmd;
    @autoreleasepool {
        NSPasteboard *pb = [sender draggingPasteboard];
        NSDictionary *opts = @{ NSPasteboardURLReadingFileURLsOnlyKey : @YES };
        NSArray<NSURL *> *urls = [pb readObjectsForClasses:@[ [NSURL class] ] options:opts];
        bool accepted = false;
        for (NSURL *url in urls) {
            if (is_supported_drop_url(url)) {
                const char *utf8 = [[url path] UTF8String];
                if (utf8) {
                    push_open_path(utf8);
                    accepted = true;
                }
            }
        }
        return accepted ? YES : NO;
    }
}

static void attach_drop_methods_to_class(Class cls) {
    if (!cls) {
        return;
    }
    char drag_sig[16];
    char drop_sig[16];
    snprintf(drag_sig, sizeof(drag_sig), "%s@:@", @encode(NSDragOperation));
    snprintf(drop_sig, sizeof(drop_sig), "%s@:@", @encode(BOOL));
    class_replaceMethod(
        cls,
        @selector(draggingEntered:),
        (IMP)oxidenes_dragging_entered,
        drag_sig
    );
    class_replaceMethod(
        cls,
        @selector(performDragOperation:),
        (IMP)oxidenes_perform_drag_operation,
        drop_sig
    );
}

static void disable_button_system_gesture(GCControllerButtonInput *btn) {
    if (!btn) {
        return;
    }
    if (@available(macOS 11.0, *)) {
        if ([btn respondsToSelector:@selector(setPreferredSystemGestureState:)]) {
            [btn setPreferredSystemGestureState:GCSystemGestureStateDisabled];
        }
    }
}

static void configure_gc_controller_system_gestures(GCController *controller) {
    if (!controller) {
        return;
    }
    if (@available(macOS 11.0, *)) {
        GCPhysicalInputProfile *profile = [controller physicalInputProfile];
        if (profile) {
            NSDictionary<NSString *, GCControllerButtonInput *> *buttons = [profile buttons];
            for (GCControllerButtonInput *btn in [buttons allValues]) {
                disable_button_system_gesture(btn);
            }
        }
    }
    GCExtendedGamepad *ext = [controller extendedGamepad];
    if (ext) {
        disable_button_system_gesture([ext buttonMenu]);
        if ([ext respondsToSelector:@selector(buttonOptions)]) {
            disable_button_system_gesture([ext buttonOptions]);
        }
        if (@available(macOS 11.0, *)) {
            if ([ext respondsToSelector:@selector(buttonHome)]) {
                disable_button_system_gesture([ext buttonHome]);
            }
        }
    }
}

static void refresh_gc_controllers_on_main(void);

@interface OxideNESMenuTarget : NSObject
- (void)handleMenuAction:(NSMenuItem *)sender;
- (void)handleOpenDocumentEvent:(NSAppleEventDescriptor *)event
                 withReplyEvent:(NSAppleEventDescriptor *)replyEvent;
- (void)refreshControllersOnMain;
- (void)handleControllerNotification:(NSNotification *)note;
- (void)handleAppDidBecomeActive:(NSNotification *)note;
- (void)handleAppDidResignActive:(NSNotification *)note;
@end

@implementation OxideNESMenuTarget
- (void)handleMenuAction:(NSMenuItem *)sender {
    if (sender) {
        push_menu_action((int)[sender tag]);
    }
}

- (void)handleOpenDocumentEvent:(NSAppleEventDescriptor *)event
                 withReplyEvent:(NSAppleEventDescriptor *)replyEvent {
    (void)replyEvent;
    @autoreleasepool {
        NSAppleEventDescriptor *direct = [event paramDescriptorForKeyword:keyDirectObject];
        if (!direct) {
            return;
        }
        NSInteger count = [direct numberOfItems];
        if (count == 0) {
            NSAppleEventDescriptor *fileDesc = [direct coerceToDescriptorType:typeFileURL];
            NSString *urlStr = [fileDesc stringValue];
            NSURL *url = urlStr ? [NSURL URLWithString:urlStr] : nil;
            if (!url && [direct stringValue]) {
                url = [NSURL fileURLWithPath:[direct stringValue]];
            }
            if (is_supported_drop_url(url)) {
                push_open_path([[url path] UTF8String]);
            }
            return;
        }
        for (NSInteger i = 1; i <= count; i++) {
            NSAppleEventDescriptor *item = [direct descriptorAtIndex:i];
            if (!item) {
                continue;
            }
            NSAppleEventDescriptor *fileDesc = [item coerceToDescriptorType:typeFileURL];
            NSString *urlStr = [fileDesc stringValue];
            NSURL *url = urlStr ? [NSURL URLWithString:urlStr] : nil;
            if (!url && [item stringValue]) {
                url = [NSURL fileURLWithPath:[item stringValue]];
            }
            if (is_supported_drop_url(url)) {
                push_open_path([[url path] UTF8String]);
            }
        }
    }
}

- (void)refreshControllersOnMain {
    refresh_gc_controllers_on_main();
}

- (void)handleControllerNotification:(NSNotification *)note {
    (void)note;
    refresh_gc_controllers_on_main();
}

- (void)handleAppDidBecomeActive:(NSNotification *)note {
    (void)note;
    __atomic_store_n(&g_app_is_active, 1, __ATOMIC_RELEASE);
    refresh_gc_controllers_on_main();
}

- (void)handleAppDidResignActive:(NSNotification *)note {
    (void)note;
    __atomic_store_n(&g_app_is_active, 0, __ATOMIC_RELEASE);
    push_menu_action(OXIDE_ACTION_APP_DEACTIVATED);
}
@end

static void refresh_gc_controllers_on_main(void) {
    if (![NSThread isMainThread]) {
        if (g_menu_target) {
            [g_menu_target performSelectorOnMainThread:@selector(refreshControllersOnMain)
                                            withObject:nil
                                         waitUntilDone:NO];
        }
        return;
    }
    @autoreleasepool {
        if (!g_gc_controllers) {
            g_gc_controllers = [[NSMutableArray alloc] init];
        }
        [g_gc_controllers removeAllObjects];
        NSArray<GCController *> *connected = [GCController controllers];
        for (GCController *controller in connected) {
            configure_gc_controller_system_gestures(controller);
            [g_gc_controllers addObject:controller];
        }
        __atomic_store_n(
            &g_has_gc_controllers,
            ([g_gc_controllers count] > 0) ? 1 : 0,
            __ATOMIC_RELEASE
        );
    }
}

static NSMenuItem *make_action_item(
    NSString *title,
    NSString *key,
    NSEventModifierFlags mask,
    int tag
) {
    NSMenuItem *item = [[NSMenuItem alloc] initWithTitle:title
                                                  action:@selector(handleMenuAction:)
                                           keyEquivalent:key];
    [item setTarget:g_menu_target];
    [item setTag:tag];
    if ([key length] > 0) {
        [item setKeyEquivalentModifierMask:mask];
    }
    return [item autorelease];
}

void oxidenes_macos_init_after_window(const char *version_utf8) {
    (void)version_utf8;
    @autoreleasepool {
        pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0);

        if (g_initialized) {
            return;
        }
        g_initialized = true;

        NSApplication *app = [NSApplication sharedApplication];
        if (!app) {
            return;
        }

        if (!g_activity_token) {
            NSActivityOptions opts =
                NSActivityUserInitiatedAllowingIdleSystemSleep | NSActivityLatencyCritical;
            g_activity_token = [[[NSProcessInfo processInfo]
                beginActivityWithOptions:opts
                                  reason:@"OxideNES 60Hz Emulation"] retain];
        }

        // Disable Press-and-Hold accent popup XPC stalls while holding gameplay keys.
        [[NSUserDefaults standardUserDefaults]
            registerDefaults:@{ @"ApplePressAndHoldEnabled" : @NO }];

        NSString *iconPath = [[NSBundle mainBundle] pathForResource:@"OxideNES" ofType:@"icns"];
        if (!iconPath || ![[NSFileManager defaultManager] fileExistsAtPath:iconPath]) {
            char exeRaw[PATH_MAX];
            uint32_t exeCap = (uint32_t)sizeof(exeRaw);
            if (_NSGetExecutablePath(exeRaw, &exeCap) == 0) {
                char resolved[PATH_MAX];
                const char *exeActual = realpath(exeRaw, resolved) ? resolved : exeRaw;
                NSString *exeStr = [NSString stringWithUTF8String:exeActual];
                if (exeStr) {
                    NSString *resCandidate = [[[exeStr stringByDeletingLastPathComponent]
                        stringByAppendingPathComponent:@"../Resources/OxideNES.icns"]
                        stringByStandardizingPath];
                    if ([[NSFileManager defaultManager] fileExistsAtPath:resCandidate]) {
                        iconPath = resCandidate;
                    }
                }
            }
        }
        if (iconPath) {
            NSImage *iconImage = [[[NSImage alloc] initWithContentsOfFile:iconPath] autorelease];
            if (iconImage) {
                [app setApplicationIconImage:iconImage];
            }
        }

        if (!g_menu_target) {
            g_menu_target = [[OxideNESMenuTarget alloc] init];
        }

        // Handle Finder double-click / "Open With" Apple Events without replacing NSApp delegate.
        [[NSAppleEventManager sharedAppleEventManager]
            setEventHandler:g_menu_target
                andSelector:@selector(handleOpenDocumentEvent:withReplyEvent:)
              forEventClass:kCoreEventClass
                 andEventID:kAEOpenDocuments];

        // Observe controller changes and app focus transitions without replacing NSApp delegate.
        NSNotificationCenter *nc = [NSNotificationCenter defaultCenter];
        [nc addObserver:g_menu_target
               selector:@selector(handleControllerNotification:)
                   name:GCControllerDidConnectNotification
                 object:nil];
        [nc addObserver:g_menu_target
               selector:@selector(handleControllerNotification:)
                   name:GCControllerDidDisconnectNotification
                 object:nil];
        if (@available(macOS 11.0, *)) {
            [nc addObserver:g_menu_target
                   selector:@selector(handleControllerNotification:)
                       name:GCControllerDidBecomeCurrentNotification
                     object:nil];
        }
        [nc addObserver:g_menu_target
               selector:@selector(handleAppDidBecomeActive:)
                   name:NSApplicationDidBecomeActiveNotification
                 object:nil];
        [nc addObserver:g_menu_target
               selector:@selector(handleAppDidResignActive:)
                   name:NSApplicationDidResignActiveNotification
                 object:nil];

        NSMenu *mainMenu = [[[NSMenu alloc] initWithTitle:@"MainMenu"] autorelease];

        // 1. Application Menu (OxideNES)
        NSMenuItem *appMenuItem = [[[NSMenuItem alloc] init] autorelease];
        NSMenu *appMenu = [[[NSMenu alloc] initWithTitle:@"OxideNES"] autorelease];
        [appMenu addItem:[[[NSMenuItem alloc]
                             initWithTitle:@"About OxideNES"
                                    action:@selector(orderFrontStandardAboutPanel:)
                             keyEquivalent:@""] autorelease]];
        [appMenu addItem:[NSMenuItem separatorItem]];
        [appMenu addItem:make_action_item(
            @"Settings…", @",", NSEventModifierFlagCommand, OXIDE_ACTION_OPEN_SETTINGS)];
        [appMenu addItem:[NSMenuItem separatorItem]];
        NSMenuItem *servicesItem = [[[NSMenuItem alloc]
            initWithTitle:@"Services" action:nil keyEquivalent:@""] autorelease];
        NSMenu *servicesMenu = [[[NSMenu alloc] initWithTitle:@"Services"] autorelease];
        [servicesItem setSubmenu:servicesMenu];
        [appMenu addItem:servicesItem];
        [app setServicesMenu:servicesMenu];
        [appMenu addItem:[NSMenuItem separatorItem]];
        [appMenu addItem:[[[NSMenuItem alloc]
                             initWithTitle:@"Hide OxideNES"
                                    action:@selector(hide:)
                             keyEquivalent:@"h"] autorelease]];
        NSMenuItem *hideOthers = [[[NSMenuItem alloc]
            initWithTitle:@"Hide Others"
                   action:@selector(hideOtherApplications:)
            keyEquivalent:@"h"] autorelease];
        [hideOthers setKeyEquivalentModifierMask:(NSEventModifierFlagCommand | NSEventModifierFlagOption)];
        [appMenu addItem:hideOthers];
        [appMenu addItem:[[[NSMenuItem alloc]
                             initWithTitle:@"Show All"
                                    action:@selector(unhideAllApplications:)
                             keyEquivalent:@""] autorelease]];
        [appMenu addItem:[NSMenuItem separatorItem]];
        [appMenu addItem:make_action_item(
            @"Quit OxideNES", @"q", NSEventModifierFlagCommand, OXIDE_ACTION_QUIT_APP)];
        [appMenuItem setSubmenu:appMenu];
        [mainMenu addItem:appMenuItem];

        // 2. File Menu
        NSMenuItem *fileMenuItem = [[[NSMenuItem alloc] init] autorelease];
        NSMenu *fileMenu = [[[NSMenu alloc] initWithTitle:@"File"] autorelease];
        [fileMenu addItem:make_action_item(
            @"ROM Library", @"l", NSEventModifierFlagCommand, OXIDE_ACTION_OPEN_ROM_SHELF)];
        [fileMenu addItem:make_action_item(
            @"Scan All ROMs (.nes / .zip)",
            @"R",
            (NSEventModifierFlagCommand | NSEventModifierFlagShift),
            OXIDE_ACTION_SCAN_LIBRARY)];
        [fileMenu addItem:[NSMenuItem separatorItem]];
        [fileMenu addItem:make_action_item(
            @"Add Extra ROM or Folder…", @"o", NSEventModifierFlagCommand, OXIDE_ACTION_OPEN_ROM)];
        [fileMenu addItem:make_action_item(
            @"Link / Watch ROM Folder…",
            @"O",
            (NSEventModifierFlagCommand | NSEventModifierFlagShift),
            OXIDE_ACTION_OPEN_FOLDER)];
        [fileMenu addItem:make_action_item(
            @"Show ROM Vault in Finder",
            @"L",
            (NSEventModifierFlagCommand | NSEventModifierFlagShift),
            OXIDE_ACTION_REVEAL_LIBRARY)];
        [fileMenu addItem:[NSMenuItem separatorItem]];
        [fileMenu addItem:make_action_item(
            @"Play OXIDE RUNNER", @"t", NSEventModifierFlagCommand, OXIDE_ACTION_PLAY_OXIDE_RUNNER)];
        [fileMenu addItem:make_action_item(
            @"Play OXIDE 3D", @"d", NSEventModifierFlagCommand, OXIDE_ACTION_PLAY_OXIDE_3D)];
        [fileMenu addItem:[NSMenuItem separatorItem]];
        [fileMenu addItem:make_action_item(
            @"Close ROM to MetaOS", @"w", NSEventModifierFlagCommand, OXIDE_ACTION_CLOSE_TO_METAOS)];
        [fileMenuItem setSubmenu:fileMenu];
        [mainMenu addItem:fileMenuItem];

        // 3. Emulation Menu
        NSMenuItem *emuMenuItem = [[[NSMenuItem alloc] init] autorelease];
        NSMenu *emuMenu = [[[NSMenu alloc] initWithTitle:@"Emulation"] autorelease];
        [emuMenu addItem:make_action_item(
            @"Pause / Resume", @"p", NSEventModifierFlagCommand, OXIDE_ACTION_TOGGLE_PAUSE)];
        [emuMenu addItem:[NSMenuItem separatorItem]];
        [emuMenu addItem:make_action_item(
            @"Quick Save State", @"s", NSEventModifierFlagCommand, OXIDE_ACTION_QUICK_SAVE_STATE)];
        [emuMenu addItem:make_action_item(
            @"Load Last Saved State",
            @"S",
            (NSEventModifierFlagCommand | NSEventModifierFlagShift),
            OXIDE_ACTION_QUICK_LOAD_STATE)];
        [emuMenu addItem:[NSMenuItem separatorItem]];
        [emuMenu addItem:make_action_item(
            @"Reset Cartridge", @"r", NSEventModifierFlagCommand, OXIDE_ACTION_RESET_CARTRIDGE)];
        [emuMenu addItem:make_action_item(
            @"Eject Cartridge", @"e", NSEventModifierFlagCommand, OXIDE_ACTION_CLOSE_TO_METAOS)];
        [emuMenu addItem:make_action_item(
            @"TV Power (Standby)",
            @"p",
            (NSEventModifierFlagCommand | NSEventModifierFlagOption),
            OXIDE_ACTION_TOGGLE_TV_POWER)];
        [emuMenu addItem:[NSMenuItem separatorItem]];
        [emuMenu addItem:make_action_item(
            @"Save Screenshot",
            @"P",
            (NSEventModifierFlagCommand | NSEventModifierFlagShift),
            OXIDE_ACTION_SAVE_SCREENSHOT)];
        [emuMenuItem setSubmenu:emuMenu];
        [mainMenu addItem:emuMenuItem];

        // 4. Window Menu
        NSMenuItem *windowMenuItem = [[[NSMenuItem alloc] init] autorelease];
        NSMenu *windowMenu = [[[NSMenu alloc] initWithTitle:@"Window"] autorelease];
        [windowMenu addItem:[[[NSMenuItem alloc]
                                initWithTitle:@"Minimize"
                                       action:@selector(performMiniaturize:)
                                keyEquivalent:@"m"] autorelease]];
        [windowMenu addItem:make_action_item(
            @"Toggle Fullscreen",
            @"f",
            (NSEventModifierFlagCommand | NSEventModifierFlagControl),
            OXIDE_ACTION_TOGGLE_FULLSCREEN)];
        [windowMenu addItem:[NSMenuItem separatorItem]];
        [windowMenu addItem:[[[NSMenuItem alloc]
                                initWithTitle:@"Bring All to Front"
                                       action:@selector(arrangeInFront:)
                                keyEquivalent:@""] autorelease]];
        [windowMenuItem setSubmenu:windowMenu];
        [mainMenu addItem:windowMenuItem];
        [app setWindowsMenu:windowMenu];

        // 5. Help Menu
        NSMenuItem *helpMenuItem = [[[NSMenuItem alloc] init] autorelease];
        NSMenu *helpMenu = [[[NSMenu alloc] initWithTitle:@"Help"] autorelease];
        [helpMenu addItem:make_action_item(
            @"Controls & Shortcuts", @"", 0, OXIDE_ACTION_TOGGLE_HELP)];
        [helpMenuItem setSubmenu:helpMenu];
        [mainMenu addItem:helpMenuItem];
        [app setHelpMenu:helpMenu];

        [app setMainMenu:mainMenu];
        [app activateIgnoringOtherApps:YES];
        __atomic_store_n(&g_app_is_active, [app isActive] ? 1 : 0, __ATOMIC_RELEASE);
        refresh_gc_controllers_on_main();
    }
}

void oxidenes_macos_attach_window_drop(void *ns_window_ptr) {
    if (!ns_window_ptr) {
        return;
    }
    @autoreleasepool {
        NSWindow *win = (NSWindow *)ns_window_ptr;
        NSArray<NSString *> *types = @[ NSPasteboardTypeFileURL ];

        attach_drop_methods_to_class([win class]);
        [win registerForDraggedTypes:types];

        NSView *content = [win contentView];
        if (content) {
            attach_drop_methods_to_class([content class]);
            [content registerForDraggedTypes:types];
            for (NSView *subview in [content subviews]) {
                attach_drop_methods_to_class([subview class]);
                [subview registerForDraggedTypes:types];
            }
        }
    }
}

bool oxidenes_macos_has_pending_events(void) {
    return __atomic_load_n(&g_pending_native_events, __ATOMIC_ACQUIRE) > 0;
}

bool oxidenes_macos_is_controller_home_down(void) {
    if (__atomic_load_n(&g_app_is_active, __ATOMIC_ACQUIRE) == 0) {
        return false;
    }
    if (__atomic_load_n(&g_has_gc_controllers, __ATOMIC_ACQUIRE) == 0) {
        return false;
    }
    if (![NSThread isMainThread]) {
        return false;
    }
    @autoreleasepool {
        if (@available(macOS 11.0, *)) {
            for (GCController *controller in g_gc_controllers) {
                GCExtendedGamepad *ext = [controller extendedGamepad];
                if (!ext) {
                    continue;
                }
                if ([ext respondsToSelector:@selector(buttonHome)]) {
                    GCControllerButtonInput *home = [ext buttonHome];
                    if (home && [home isPressed]) {
                        return true;
                    }
                }
            }
        }
        return false;
    }
}

int oxidenes_macos_pop_menu_action(void) {
    int action = 0;
    pthread_mutex_lock(&g_queue_mutex);
    if (g_action_count > 0) {
        action = g_action_queue[g_action_head];
        g_action_head = (g_action_head + 1) % OXIDE_QUEUE_CAP;
        g_action_count -= 1;
        __atomic_fetch_sub(&g_pending_native_events, 1, __ATOMIC_RELEASE);
    }
    pthread_mutex_unlock(&g_queue_mutex);
    return action;
}

bool oxidenes_macos_pop_open_path(char *buf, size_t cap) {
    if (!buf || cap == 0) {
        return false;
    }
    char *queued = NULL;
    pthread_mutex_lock(&g_queue_mutex);
    if (g_path_count > 0) {
        queued = g_path_queue[g_path_head];
        g_path_queue[g_path_head] = NULL;
        g_path_head = (g_path_head + 1) % OXIDE_QUEUE_CAP;
        g_path_count -= 1;
        __atomic_fetch_sub(&g_pending_native_events, 1, __ATOMIC_RELEASE);
    }
    pthread_mutex_unlock(&g_queue_mutex);
    if (!queued) {
        return false;
    }
    size_t len = strlen(queued);
    if (len >= cap) {
        len = cap - 1;
    }
    memcpy(buf, queued, len);
    buf[len] = '\0';
    free(queued);
    return true;
}

bool oxidenes_macos_pick_rom_file(const char *initial_dir_utf8, char *out_buf, size_t cap) {
    if (!out_buf || cap == 0) {
        return false;
    }
    @autoreleasepool {
        NSOpenPanel *panel = [NSOpenPanel openPanel];
        [panel setTitle:@"Add NES ROM or Folder (.nes / .zip)"];
        [panel setPrompt:@"Open / Link"];
        [panel setCanChooseFiles:YES];
        [panel setCanChooseDirectories:YES];
        [panel setAllowsMultipleSelection:NO];
        [panel setAllowedFileTypes:@[ @"nes", @"NES", @"zip", @"ZIP" ]];
        if (initial_dir_utf8 && initial_dir_utf8[0] != '\0') {
            NSString *dir = [NSString stringWithUTF8String:initial_dir_utf8];
            if (dir) {
                BOOL isDir = NO;
                if ([[NSFileManager defaultManager] fileExistsAtPath:dir isDirectory:&isDir] && isDir) {
                    [panel setDirectoryURL:[NSURL fileURLWithPath:dir isDirectory:YES]];
                }
            }
        }
        if ([panel runModal] == NSModalResponseOK) {
            NSURL *url = [panel URL];
            const char *path = [[url path] UTF8String];
            if (path && path[0] != '\0') {
                size_t len = strlen(path);
                if (len >= cap) {
                    len = cap - 1;
                }
                memcpy(out_buf, path, len);
                out_buf[len] = '\0';
                return true;
            }
        }
        return false;
    }
}

bool oxidenes_macos_pick_rom_folder(const char *initial_dir_utf8, char *out_buf, size_t cap) {
    if (!out_buf || cap == 0) {
        return false;
    }
    @autoreleasepool {
        NSOpenPanel *panel = [NSOpenPanel openPanel];
        [panel setTitle:@"Select NES ROM Folder"];
        [panel setPrompt:@"Select Folder"];
        [panel setCanChooseFiles:NO];
        [panel setCanChooseDirectories:YES];
        [panel setCanCreateDirectories:YES];
        [panel setAllowsMultipleSelection:NO];
        if (initial_dir_utf8 && initial_dir_utf8[0] != '\0') {
            NSString *dir = [NSString stringWithUTF8String:initial_dir_utf8];
            if (dir) {
                BOOL isDir = NO;
                if ([[NSFileManager defaultManager] fileExistsAtPath:dir isDirectory:&isDir] && isDir) {
                    [panel setDirectoryURL:[NSURL fileURLWithPath:dir isDirectory:YES]];
                }
            }
        }
        if ([panel runModal] == NSModalResponseOK) {
            NSURL *url = [panel URL];
            const char *path = [[url path] UTF8String];
            if (path && path[0] != '\0') {
                size_t len = strlen(path);
                if (len >= cap) {
                    len = cap - 1;
                }
                memcpy(out_buf, path, len);
                out_buf[len] = '\0';
                return true;
            }
        }
        return false;
    }
}

bool oxidenes_macos_primary_screen_size(uint32_t *out_w, uint32_t *out_h) {
    @autoreleasepool {
        NSScreen *screen = [NSScreen mainScreen];
        if (!screen) {
            NSArray<NSScreen *> *screens = [NSScreen screens];
            if ([screens count] > 0) {
                screen = [screens objectAtIndex:0];
            }
        }
        if (!screen) {
            return false;
        }
        NSRect frame = [screen frame];
        if (frame.size.width <= 0.0 || frame.size.height <= 0.0) {
            return false;
        }
        if (out_w) {
            *out_w = (uint32_t)frame.size.width;
        }
        if (out_h) {
            *out_h = (uint32_t)frame.size.height;
        }
        return true;
    }
}

bool oxidenes_macos_open_url(const char *url_utf8) {
    if (!url_utf8 || url_utf8[0] == '\0') {
        return false;
    }
    @autoreleasepool {
        NSString *str = [NSString stringWithUTF8String:url_utf8];
        if (!str) {
            return false;
        }
        NSURL *url = [NSURL URLWithString:str];
        if (!url) {
            return false;
        }
        return [[NSWorkspace sharedWorkspace] openURL:url] ? true : false;
    }
}

bool oxidenes_macos_reveal_folder(const char *path_utf8) {
    if (!path_utf8 || path_utf8[0] == '\0') {
        return false;
    }
    @autoreleasepool {
        NSString *str = [NSString stringWithUTF8String:path_utf8];
        if (!str) {
            return false;
        }
        NSURL *url = [NSURL fileURLWithPath:str isDirectory:YES];
        if (!url) {
            return false;
        }
        return [[NSWorkspace sharedWorkspace] openURL:url] ? true : false;
    }
}

static MTKView *find_mtk_view(NSWindow *win) {
    if (!win) {
        return nil;
    }
    NSView *content = [win contentView];
    if (!content) {
        return nil;
    }
    if ([content isKindOfClass:[MTKView class]]) {
        return (MTKView *)content;
    }
    for (NSView *subview in [content subviews]) {
        if ([subview isKindOfClass:[MTKView class]]) {
            return (MTKView *)subview;
        }
    }
    return nil;
}

static bool g_key_swizzled = false;
static uint64_t g_keydown_bits[4] = { 0, 0, 0, 0 };
static void (*g_orig_key_down)(id, SEL, NSEvent *) = NULL;
static void (*g_orig_key_up)(id, SEL, NSEvent *) = NULL;
static void (*g_orig_resign_key_window)(id, SEL) = NULL;

static void oxidenes_fast_key_down(id self, SEL _cmd, NSEvent *event) {
    if (event) {
        unsigned short kc = [event keyCode];
        if (kc < 256) {
            uint64_t mask = 1ULL << (kc & 63);
            if ([event isARepeat] && (g_keydown_bits[kc >> 6] & mask) != 0) {
                return;
            }
            g_keydown_bits[kc >> 6] |= mask;
        }
    }
    if (g_orig_key_down) {
        g_orig_key_down(self, _cmd, event);
    }
}

static void oxidenes_fast_key_up(id self, SEL _cmd, NSEvent *event) {
    if (event) {
        unsigned short kc = [event keyCode];
        if (kc < 256) {
            g_keydown_bits[kc >> 6] &= ~(1ULL << (kc & 63));
        }
    }
    if (g_orig_key_up) {
        g_orig_key_up(self, _cmd, event);
    }
}

static void oxidenes_fast_resign_key_window(id self, SEL _cmd) {
    memset(g_keydown_bits, 0, sizeof(g_keydown_bits));
    if (g_orig_resign_key_window) {
        g_orig_resign_key_window(self, _cmd);
    }
}

static void install_fast_key_handlers(NSWindow *win) {
    if (g_key_swizzled || !win) {
        return;
    }
    Class cls = [win class];
    if (!cls) {
        return;
    }
    g_key_swizzled = true;

    SEL keyDownSel = @selector(keyDown:);
    g_orig_key_down =
        (void (*)(id, SEL, NSEvent *))class_getMethodImplementation(cls, keyDownSel);
    class_replaceMethod(cls, keyDownSel, (IMP)oxidenes_fast_key_down, "v@:@");

    SEL keyUpSel = @selector(keyUp:);
    g_orig_key_up =
        (void (*)(id, SEL, NSEvent *))class_getMethodImplementation(cls, keyUpSel);
    class_replaceMethod(cls, keyUpSel, (IMP)oxidenes_fast_key_up, "v@:@");

    SEL resignSel = @selector(resignKeyWindow);
    g_orig_resign_key_window = (void (*)(id, SEL))class_getMethodImplementation(cls, resignSel);
    class_replaceMethod(cls, resignSel, (IMP)oxidenes_fast_resign_key_window, "v@:");
}

void oxidenes_macos_configure_window_presenter(void *ns_window_ptr) {
    if (!ns_window_ptr) {
        return;
    }
    @autoreleasepool {
        NSWindow *win = (NSWindow *)ns_window_ptr;
        install_fast_key_handlers(win);
        MTKView *mtk = find_mtk_view(win);
        if (!mtk) {
            return;
        }
        // Switch MTKView off its independent 60 Hz CADisplayLink/timer so only
        // OxideNES's paced loop triggers GPU presents once per completed buffer.
        [mtk setPaused:YES];
        [mtk setEnableSetNeedsDisplay:NO];

        CALayer *layer = [mtk layer];
        if ([layer isKindOfClass:[CAMetalLayer class]]) {
            CAMetalLayer *metalLayer = (CAMetalLayer *)layer;
            [metalLayer setPresentsWithTransaction:NO];
            if ([metalLayer respondsToSelector:@selector(setMaximumDrawableCount:)]) {
                [metalLayer setMaximumDrawableCount:2];
            }
        }
    }
}

void oxidenes_macos_present_window_frame(void *ns_window_ptr) {
    if (!ns_window_ptr) {
        return;
    }
    @autoreleasepool {
        NSWindow *win = (NSWindow *)ns_window_ptr;
        if ([win isMiniaturized]) {
            return;
        }
        MTKView *mtk = find_mtk_view(win);
        if (mtk) {
            // Clear minifb's redundant dirty mark on the non-Metal wrapper view.
            NSView *content = [win contentView];
            if (content && content != mtk) {
                [content setNeedsDisplay:NO];
                NSView *superView = [content superview];
                if (superView && superView != mtk) {
                    [superView setNeedsDisplay:NO];
                }
            }
            [mtk draw];
        }
    }
}

void oxidenes_macos_set_background_thread_qos(void) {
    pthread_set_qos_class_self_np(QOS_CLASS_UTILITY, 0);
}
