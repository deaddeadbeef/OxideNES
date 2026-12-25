//! Controller-friendly 1980s 8-bit virtual keyboard for MetaOS and pause modals.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VkbMode {
    #[default]
    Search,
    GameGenie,
    NetplayAddr,
    NetplayPort,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VkbLayout {
    #[default]
    Alpha1980s,
    Qwerty1980s,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VkbOutcome {
    None,
    Edited,
    Submitted,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CommandKey {
    Space,
    Backspace,
    Clear,
    ToggleLayout,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VkbInput {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub confirm: bool,
    pub back: bool,
    pub select: bool,
    pub space: bool,
    pub backspace: bool,
    pub submit: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualKeyboardState {
    pub open: bool,
    pub mode: VkbMode,
    pub layout: VkbLayout,
    pub row: usize,
    pub col: usize,
    pub blink_timer: u8,
    pub footer_override: Option<&'static str>,
}

impl Default for VirtualKeyboardState {
    fn default() -> Self {
        Self {
            open: false,
            mode: VkbMode::Search,
            layout: VkbLayout::Alpha1980s,
            row: 0,
            col: 0,
            blink_timer: 0,
            footer_override: None,
        }
    }
}

const ALPHA_ROWS: [[char; 10]; 4] = [
    ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J'],
    ['K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T'],
    ['U', 'V', 'W', 'X', 'Y', 'Z', '-', '_', '.', ':'],
    ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'],
];

const QWERTY_ROWS: [[char; 10]; 4] = [
    ['1', '2', '3', '4', '5', '6', '7', '8', '9', '0'],
    ['Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P'],
    ['A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L', ':'],
    ['Z', 'X', 'C', 'V', 'B', 'N', 'M', '-', '.', '/'],
];

const GENIE_ROWS: [[char; 8]; 2] = [
    ['A', 'E', 'G', 'I', 'K', 'L', 'N', 'O'],
    ['P', 'S', 'T', 'U', 'V', 'X', 'Y', 'Z'],
];

const NETPLAY_ADDR_ROWS: [[char; 6]; 2] = [
    ['0', '1', '2', '3', '4', '5'],
    ['6', '7', '8', '9', '.', ':'],
];

const NETPLAY_PORT_ROWS: [[char; 5]; 2] = [['0', '1', '2', '3', '4'], ['5', '6', '7', '8', '9']];

const SEARCH_COMMANDS: [CommandKey; 5] = [
    CommandKey::Space,
    CommandKey::Backspace,
    CommandKey::Clear,
    CommandKey::ToggleLayout,
    CommandKey::Done,
];

const MODAL_COMMANDS: [CommandKey; 3] =
    [CommandKey::Backspace, CommandKey::Clear, CommandKey::Done];

#[derive(Clone, Copy)]
struct DeckGeometry {
    box_x: usize,
    box_y: usize,
    box_w: usize,
    box_h: usize,
    reg_x: usize,
    reg_y: usize,
    reg_w: usize,
    reg_h: usize,
    grid_x: usize,
    grid_y: usize,
    key_w: usize,
    key_h: usize,
    step_x: usize,
    step_y: usize,
    char_rows: usize,
    char_cols: usize,
    cmd_y: usize,
    cmd_h: usize,
    cmd_spans: &'static [(usize, usize)],
    footer_y: usize,
}

const SEARCH_CMD_SPANS: [(usize, usize); 5] =
    [(27, 64), (68, 105), (109, 146), (150, 187), (191, 228)];

const MODAL_CMD_SPANS: [(usize, usize); 3] = [(40, 94), (101, 155), (162, 216)];

impl VkbMode {
    pub fn max_len(self) -> usize {
        match self {
            Self::Search => 24,
            Self::GameGenie => 8,
            Self::NetplayAddr => 21,
            Self::NetplayPort => 5,
        }
    }

    fn geometry(self) -> DeckGeometry {
        match self {
            Self::Search => DeckGeometry {
                box_x: 20,
                box_y: 92,
                box_w: 216,
                box_h: 130,
                reg_x: 26,
                reg_y: 98,
                reg_w: 204,
                reg_h: 14,
                grid_x: 29,
                grid_y: 117,
                key_w: 18,
                key_h: 13,
                step_x: 20,
                step_y: 15,
                char_rows: 4,
                char_cols: 10,
                cmd_y: 180,
                cmd_h: 16,
                cmd_spans: &SEARCH_CMD_SPANS,
                footer_y: 204,
            },
            Self::GameGenie => DeckGeometry {
                box_x: 32,
                box_y: 78,
                box_w: 192,
                box_h: 118,
                reg_x: 38,
                reg_y: 84,
                reg_w: 180,
                reg_h: 16,
                grid_x: 41,
                grid_y: 105,
                key_w: 19,
                key_h: 18,
                step_x: 22,
                step_y: 22,
                char_rows: 2,
                char_cols: 8,
                cmd_y: 153,
                cmd_h: 17,
                cmd_spans: &MODAL_CMD_SPANS,
                footer_y: 178,
            },
            Self::NetplayAddr => DeckGeometry {
                box_x: 32,
                box_y: 84,
                box_w: 192,
                box_h: 110,
                reg_x: 38,
                reg_y: 90,
                reg_w: 180,
                reg_h: 15,
                grid_x: 44,
                grid_y: 110,
                key_w: 24,
                key_h: 18,
                step_x: 28,
                step_y: 21,
                char_rows: 2,
                char_cols: 6,
                cmd_y: 156,
                cmd_h: 16,
                cmd_spans: &MODAL_CMD_SPANS,
                footer_y: 179,
            },
            Self::NetplayPort => DeckGeometry {
                box_x: 32,
                box_y: 84,
                box_w: 192,
                box_h: 110,
                reg_x: 38,
                reg_y: 90,
                reg_w: 180,
                reg_h: 15,
                grid_x: 48,
                grid_y: 110,
                key_w: 28,
                key_h: 18,
                step_x: 32,
                step_y: 21,
                char_rows: 2,
                char_cols: 5,
                cmd_y: 156,
                cmd_h: 16,
                cmd_spans: &MODAL_CMD_SPANS,
                footer_y: 179,
            },
        }
    }
}

impl VirtualKeyboardState {
    pub fn open_with_mode(&mut self, mode: VkbMode) {
        self.open = true;
        self.mode = mode;
        self.row = 0;
        self.col = 0;
        self.blink_timer = 0;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn tick_blink(&mut self) {
        self.blink_timer = (self.blink_timer + 1) % 40;
    }

    pub fn total_rows(&self) -> usize {
        self.mode.geometry().char_rows + 1
    }

    pub fn row_len(&self, row: usize) -> usize {
        let geom = self.mode.geometry();
        if row < geom.char_rows {
            geom.char_cols
        } else {
            geom.cmd_spans.len()
        }
    }

    pub fn char_at(&self, row: usize, col: usize) -> Option<char> {
        match self.mode {
            VkbMode::Search => {
                let grid = match self.layout {
                    VkbLayout::Alpha1980s => &ALPHA_ROWS,
                    VkbLayout::Qwerty1980s => &QWERTY_ROWS,
                };
                grid.get(row).and_then(|r| r.get(col)).copied()
            }
            VkbMode::GameGenie => GENIE_ROWS.get(row).and_then(|r| r.get(col)).copied(),
            VkbMode::NetplayAddr => NETPLAY_ADDR_ROWS.get(row).and_then(|r| r.get(col)).copied(),
            VkbMode::NetplayPort => NETPLAY_PORT_ROWS.get(row).and_then(|r| r.get(col)).copied(),
        }
    }

    fn command_at(&self, col: usize) -> Option<CommandKey> {
        match self.mode {
            VkbMode::Search => SEARCH_COMMANDS.get(col).copied(),
            VkbMode::GameGenie | VkbMode::NetplayAddr | VkbMode::NetplayPort => {
                MODAL_COMMANDS.get(col).copied()
            }
        }
    }

    fn command_label(&self, cmd: CommandKey) -> &'static str {
        match cmd {
            CommandKey::Space => "SPC",
            CommandKey::Backspace => "RUB",
            CommandKey::Clear => "CLR",
            CommandKey::ToggleLayout => match self.layout {
                VkbLayout::Alpha1980s => "QWE",
                VkbLayout::Qwerty1980s => "ABC",
            },
            CommandKey::Done => "END",
        }
    }

    fn move_cursor(&mut self, dr: isize, dc: isize) {
        let geom = self.mode.geometry();
        let rows = geom.char_rows + 1;
        let cmd_row = geom.char_rows;
        let cmd_len = geom.cmd_spans.len();

        if dr != 0 {
            let prev_row = self.row;
            self.row = ((self.row as isize + dr).rem_euclid(rows as isize)) as usize;
            if prev_row < cmd_row && self.row == cmd_row {
                self.col = (self.col * cmd_len / geom.char_cols.max(1)).min(cmd_len - 1);
            } else if prev_row == cmd_row && self.row < cmd_row {
                self.col = (self.col * geom.char_cols / cmd_len.max(1)).min(geom.char_cols - 1);
            }
        }

        if dc != 0 {
            let cols = self.row_len(self.row);
            self.col = ((self.col as isize + dc).rem_euclid(cols as isize)) as usize;
        }
    }

    fn activate_cell(&mut self, buf: &mut String) -> VkbOutcome {
        let geom = self.mode.geometry();
        if self.row < geom.char_rows {
            if let Some(ch) = self.char_at(self.row, self.col) {
                if buf.chars().count() < self.mode.max_len() {
                    buf.push(ch);
                    return VkbOutcome::Edited;
                }
            }
            return VkbOutcome::None;
        }
        match self.command_at(self.col) {
            Some(CommandKey::Space) => {
                if self.mode == VkbMode::Search && buf.chars().count() < self.mode.max_len() {
                    buf.push(' ');
                    VkbOutcome::Edited
                } else {
                    VkbOutcome::None
                }
            }
            Some(CommandKey::Backspace) => {
                if buf.pop().is_some() {
                    VkbOutcome::Edited
                } else {
                    VkbOutcome::None
                }
            }
            Some(CommandKey::Clear) => {
                if !buf.is_empty() {
                    buf.clear();
                    VkbOutcome::Edited
                } else {
                    VkbOutcome::None
                }
            }
            Some(CommandKey::ToggleLayout) => {
                if self.mode == VkbMode::Search {
                    self.layout = match self.layout {
                        VkbLayout::Alpha1980s => VkbLayout::Qwerty1980s,
                        VkbLayout::Qwerty1980s => VkbLayout::Alpha1980s,
                    };
                }
                VkbOutcome::None
            }
            Some(CommandKey::Done) => {
                self.open = false;
                VkbOutcome::Submitted
            }
            None => VkbOutcome::None,
        }
    }

    pub fn step(&mut self, input: VkbInput, buf: &mut String) -> VkbOutcome {
        if !self.open {
            return VkbOutcome::None;
        }
        self.tick_blink();

        if input.submit {
            self.open = false;
            return VkbOutcome::Submitted;
        }
        if input.select && self.mode == VkbMode::Search {
            self.layout = match self.layout {
                VkbLayout::Alpha1980s => VkbLayout::Qwerty1980s,
                VkbLayout::Qwerty1980s => VkbLayout::Alpha1980s,
            };
        }
        if input.up {
            self.move_cursor(-1, 0);
        }
        if input.down {
            self.move_cursor(1, 0);
        }
        if input.left {
            self.move_cursor(0, -1);
        }
        if input.right {
            self.move_cursor(0, 1);
        }

        if input.space && self.mode == VkbMode::Search && buf.chars().count() < self.mode.max_len()
        {
            buf.push(' ');
            return VkbOutcome::Edited;
        }
        if input.backspace {
            if buf.pop().is_some() {
                return VkbOutcome::Edited;
            }
            return VkbOutcome::None;
        }
        if input.back {
            if buf.pop().is_some() {
                return VkbOutcome::Edited;
            }
            self.open = false;
            return VkbOutcome::Closed;
        }
        if input.confirm {
            return self.activate_cell(buf);
        }
        VkbOutcome::None
    }

    pub fn hit_test(&self, nx: usize, ny: usize) -> Option<(usize, usize)> {
        if !self.open {
            return None;
        }
        let geom = self.mode.geometry();
        for r in 0..geom.char_rows {
            let ky = geom.grid_y + r * geom.step_y;
            if ny >= ky && ny < ky + geom.key_h {
                for c in 0..geom.char_cols {
                    let kx = geom.grid_x + c * geom.step_x;
                    if nx >= kx && nx < kx + geom.key_w {
                        return Some((r, c));
                    }
                }
            }
        }
        if ny >= geom.cmd_y && ny < geom.cmd_y + geom.cmd_h {
            for (c, &(x0, x1)) in geom.cmd_spans.iter().enumerate() {
                if nx >= x0 && nx < x1 {
                    return Some((geom.char_rows, c));
                }
            }
        }
        None
    }

    pub fn contains_point(&self, nx: usize, ny: usize) -> bool {
        if !self.open {
            return false;
        }
        let geom = self.mode.geometry();
        nx >= geom.box_x
            && nx < geom.box_x + geom.box_w
            && ny >= geom.box_y
            && ny < geom.box_y + geom.box_h
    }

    pub fn render(&self, fb: &mut [u32], text: &str, match_count: Option<usize>) {
        self.render_with_footer(fb, text, match_count, self.footer_override);
    }

    pub fn render_with_footer(
        &self,
        fb: &mut [u32],
        text: &str,
        match_count: Option<usize>,
        footer_override: Option<&str>,
    ) {
        if !self.open || fb.len() < 256 * 240 {
            return;
        }
        let geom = self.mode.geometry();
        let x0 = geom.box_x;
        let y0 = geom.box_y;
        let x1 = (geom.box_x + geom.box_w).min(256);
        let y1 = (geom.box_y + geom.box_h).min(240);

        const DECK_BG: u32 = 0x081028;
        const RIM_DARK: u32 = 0x040710;
        const GOLD: u32 = 0xF8B800;
        const CYAN: u32 = 0x58D8D0;
        const LED_BG: u32 = 0x03060E;
        const LED_BORDER: u32 = 0x245C7A;
        const KEY_FACE: u32 = 0x16264A;
        const KEY_TOP: u32 = 0x3E64A8;
        const KEY_LEFT: u32 = 0x2E4E88;
        const KEY_SHADOW: u32 = 0x050914;
        const KEY_RSHADOW: u32 = 0x0A1228;
        const KEY_SEL_FACE: u32 = 0x6A4408;
        const KEY_SEL_INNER: u32 = 0xFFF4B8;
        const KEY_END_FACE: u32 = 0x104432;
        const KEY_END_TOP: u32 = 0x289868;
        const KEY_END_SEL: u32 = 0x1A684C;
        const TEXT_NORMAL: u32 = 0xDCE8FF;
        const TEXT_WHITE: u32 = 0xFFFFFF;
        const TEXT_DIM: u32 = 0x7A90B8;

        // 1. Solid deck background with faint horizontal 1980s hardware ribbing
        for y in y0..y1 {
            let shade = if y % 4 == 0 { 0x060C20 } else { DECK_BG };
            for x in x0..x1 {
                fb[y * 256 + x] = shade;
            }
        }

        // 2. Classic 8-bit double bezel border (outer dark, gold rim, cyan inner rule)
        for x in x0..x1 {
            fb[y0 * 256 + x] = RIM_DARK;
            fb[(y1 - 1) * 256 + x] = RIM_DARK;
            if y0 + 1 < y1 {
                fb[(y0 + 1) * 256 + x] = GOLD;
            }
            if y1 >= 2 && y1 - 2 > y0 {
                fb[(y1 - 2) * 256 + x] = GOLD;
            }
            if x >= x0 + 3 && x + 3 < x1 {
                if y0 + 3 < y1 {
                    fb[(y0 + 3) * 256 + x] = CYAN;
                }
                if y1 >= 4 && y1 - 4 > y0 {
                    fb[(y1 - 4) * 256 + x] = CYAN;
                }
            }
        }
        for y in y0..y1 {
            fb[y * 256 + x0] = RIM_DARK;
            fb[y * 256 + (x1 - 1)] = RIM_DARK;
            if x0 + 1 < x1 {
                fb[y * 256 + x0 + 1] = GOLD;
            }
            if x1 >= 2 && x1 - 2 > x0 {
                fb[y * 256 + x1 - 2] = GOLD;
            }
            if y >= y0 + 3 && y + 3 < y1 {
                if x0 + 3 < x1 {
                    fb[y * 256 + x0 + 3] = CYAN;
                }
                if x1 >= 4 && x1 - 4 > x0 {
                    fb[y * 256 + x1 - 4] = CYAN;
                }
            }
        }
        // Corner 2x2 rivets
        for (rx, ry) in [
            (x0 + 3, y0 + 3),
            (x1 - 5, y0 + 3),
            (x0 + 3, y1 - 5),
            (x1 - 5, y1 - 5),
        ] {
            for dy in 0..2 {
                for dx in 0..2 {
                    fb[(ry + dy) * 256 + (rx + dx)] = GOLD;
                }
            }
        }

        // 3. Recessed LED input display well
        let rx0 = geom.reg_x;
        let ry0 = geom.reg_y;
        let rx1 = (geom.reg_x + geom.reg_w).min(256);
        let ry1 = (geom.reg_y + geom.reg_h).min(240);
        for y in ry0..ry1 {
            for x in rx0..rx1 {
                let border = x == rx0 || x + 1 == rx1 || y == ry0 || y + 1 == ry1;
                fb[y * 256 + x] = if border { LED_BORDER } else { LED_BG };
            }
        }

        let (prefix, max_text_chars) = match self.mode {
            VkbMode::Search => ("FIND>", 12usize),
            VkbMode::GameGenie => ("GG>", 8usize),
            VkbMode::NetplayAddr => ("IP>", 17usize),
            VkbMode::NetplayPort => ("PORT>", 6usize),
        };
        let text_ty = ry0 + (geom.reg_h.saturating_sub(8)) / 2;
        draw_text_px(fb, prefix, rx0 + 4, text_ty, CYAN);

        let upper = text.to_ascii_uppercase();
        let chars: Vec<char> = upper.chars().collect();
        let shown: String = if chars.len() > max_text_chars {
            chars[chars.len() - max_text_chars..].iter().collect()
        } else {
            upper.clone()
        };
        let tx_start = rx0 + 4 + prefix.chars().count() * 8;
        draw_text_px(fb, &shown, tx_start, text_ty, TEXT_WHITE);

        // Blinking 1980s solid block cursor
        if self.blink_timer < 24 {
            let cx = tx_start + shown.chars().count() * 8 + 1;
            if cx + 6 < rx1 {
                for dy in 0..7 {
                    for dx in 0..6 {
                        fb[(text_ty + dy) * 256 + (cx + dx)] = GOLD;
                    }
                }
            }
        }

        // Right match counter badge in Search mode
        if self.mode == VkbMode::Search {
            if let Some(count) = match_count {
                let badge = format!("{count}HIT");
                let bx = rx1.saturating_sub(badge.len() * 8 + 4);
                let b_color = if count == 0 { 0xF86050 } else { GOLD };
                draw_text_px(fb, &badge, bx, text_ty, b_color);
            }
        }

        // 4. Sculpted 3D character keycaps
        for r in 0..geom.char_rows {
            let ky0 = geom.grid_y + r * geom.step_y;
            for c in 0..geom.char_cols {
                let Some(ch) = self.char_at(r, c) else {
                    continue;
                };
                let kx0 = geom.grid_x + c * geom.step_x;
                let selected = self.row == r && self.col == c;
                draw_keycap(
                    fb,
                    kx0,
                    ky0,
                    geom.key_w,
                    geom.key_h,
                    selected,
                    false,
                    KEY_FACE,
                    KEY_TOP,
                    KEY_LEFT,
                    KEY_SHADOW,
                    KEY_RSHADOW,
                    KEY_SEL_FACE,
                    GOLD,
                    KEY_SEL_INNER,
                );
                let gx = kx0 + (geom.key_w.saturating_sub(8)) / 2;
                let gy = ky0 + (geom.key_h.saturating_sub(7)) / 2;
                draw_char_px(
                    fb,
                    ch,
                    gx,
                    gy,
                    if selected { TEXT_WHITE } else { TEXT_NORMAL },
                );
            }
        }

        // 5. Bottom sculpted command keycaps row
        let cmd_row = geom.char_rows;
        for (c, &(cx0, cx1)) in geom.cmd_spans.iter().enumerate() {
            let Some(cmd) = self.command_at(c) else {
                continue;
            };
            let w = cx1 - cx0;
            let selected = self.row == cmd_row && self.col == c;
            let is_done = cmd == CommandKey::Done;
            draw_keycap(
                fb,
                cx0,
                geom.cmd_y,
                w,
                geom.cmd_h,
                selected,
                is_done,
                if is_done { KEY_END_FACE } else { 0x1B2B44 },
                if is_done { KEY_END_TOP } else { KEY_TOP },
                if is_done { KEY_END_TOP } else { KEY_LEFT },
                KEY_SHADOW,
                KEY_RSHADOW,
                if is_done { KEY_END_SEL } else { KEY_SEL_FACE },
                GOLD,
                KEY_SEL_INNER,
            );
            let label = self.command_label(cmd);
            let lx = cx0 + (w.saturating_sub(label.len() * 8)) / 2;
            let ly = geom.cmd_y + (geom.cmd_h.saturating_sub(7)) / 2;
            draw_text_px(
                fb,
                label,
                lx,
                ly,
                if selected || is_done {
                    TEXT_WHITE
                } else {
                    TEXT_NORMAL
                },
            );
        }

        // 6. Compact bottom legend
        let footer = footer_override
            .or(self.footer_override)
            .unwrap_or(match self.mode {
                VkbMode::Search => "A:KEY B:RUB X:SPC START:OK",
                VkbMode::GameGenie | VkbMode::NetplayAddr | VkbMode::NetplayPort => {
                    "A:KEY B:RUB START:OK"
                }
            });
        let fw = footer.len() * 4;
        let fx = x0 + (geom.box_w.saturating_sub(fw)) / 2;
        draw_mini_text(fb, footer, fx, geom.footer_y, TEXT_DIM);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_keycap(
    fb: &mut [u32],
    x0: usize,
    y0: usize,
    w: usize,
    h: usize,
    selected: bool,
    _accent: bool,
    face: u32,
    top_bevel: u32,
    left_bevel: u32,
    bottom_shadow: u32,
    right_shadow: u32,
    sel_face: u32,
    sel_rim: u32,
    sel_inner: u32,
) {
    let x1 = (x0 + w).min(256);
    let y1 = (y0 + h).min(240);
    for y in y0..y1 {
        let ly = y - y0;
        for x in x0..x1 {
            let lx = x - x0;
            let color = if selected {
                if lx == 0 || lx + 1 == w || ly == 0 || ly + 1 == h {
                    sel_rim
                } else if lx == 1 || lx + 2 == w || ly == 1 || ly + 2 == h {
                    sel_inner
                } else {
                    sel_face
                }
            } else if ly + 1 == h {
                bottom_shadow
            } else if lx + 1 == w {
                right_shadow
            } else if ly == 0 {
                top_bevel
            } else if lx == 0 {
                left_bevel
            } else {
                face
            };
            fb[y * 256 + x] = color;
        }
    }
}

fn draw_char_px(fb: &mut [u32], ch: char, px: usize, py: usize, color: u32) {
    let glyph = font_glyph_8x8(ch);
    for (row, &bits) in glyph.iter().enumerate() {
        let y = py + row;
        if y >= 240 {
            break;
        }
        for col in 0..8 {
            if bits & (0x80 >> col) != 0 {
                let x = px + col;
                if x < 256 {
                    fb[y * 256 + x] = color;
                }
            }
        }
    }
}

fn draw_text_px(fb: &mut [u32], text: &str, px: usize, py: usize, color: u32) {
    for (i, ch) in text.chars().enumerate() {
        draw_char_px(fb, ch, px + i * 8, py, color);
    }
}

fn mini_glyph(ch: char) -> [u8; 5] {
    match ch.to_ascii_uppercase() {
        'A' => [0b111, 0b101, 0b111, 0b101, 0b101],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'G' => [0b111, 0b100, 0b101, 0b101, 0b111],
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'J' => [0b001, 0b001, 0b001, 0b101, 0b111],
        'K' => [0b101, 0b110, 0b100, 0b110, 0b101],
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b111, 0b101, 0b101, 0b101, 0b101],
        'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'P' => [0b111, 0b101, 0b111, 0b100, 0b100],
        'Q' => [0b111, 0b101, 0b101, 0b111, 0b001],
        'R' => [0b111, 0b101, 0b111, 0b110, 0b101],
        'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        '/' => [0b001, 0b001, 0b010, 0b100, 0b100],
        '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        ':' => [0b000, 0b010, 0b000, 0b010, 0b000],
        _ => [0; 5],
    }
}

fn draw_mini_text(fb: &mut [u32], text: &str, px: usize, py: usize, color: u32) {
    let mut cx = px;
    for ch in text.chars() {
        let g = mini_glyph(ch);
        for (row, &bits) in g.iter().enumerate() {
            let y = py + row;
            if y >= 240 {
                break;
            }
            for col in 0..3 {
                if bits & (0b100 >> col) != 0 {
                    let x = cx + col;
                    if x < 256 {
                        fb[y * 256 + x] = color;
                    }
                }
            }
        }
        cx += 4;
    }
}

/// Canonical 8x8 bitmap font shared across MetaOS and virtual keyboard.
pub fn font_glyph_8x8(ch: char) -> [u8; 8] {
    let ch = if ch.is_ascii_lowercase() {
        ch.to_ascii_uppercase()
    } else {
        ch
    };
    match ch {
        'A' => [0x18, 0x3C, 0x66, 0x66, 0x7E, 0x66, 0x66, 0x00],
        'B' => [0x7C, 0x66, 0x66, 0x7C, 0x66, 0x66, 0x7C, 0x00],
        'C' => [0x3C, 0x66, 0x60, 0x60, 0x60, 0x66, 0x3C, 0x00],
        'D' => [0x78, 0x6C, 0x66, 0x66, 0x66, 0x6C, 0x78, 0x00],
        'E' => [0x7E, 0x60, 0x60, 0x7C, 0x60, 0x60, 0x7E, 0x00],
        'F' => [0x7E, 0x60, 0x60, 0x7C, 0x60, 0x60, 0x60, 0x00],
        'G' => [0x3C, 0x66, 0x60, 0x6E, 0x66, 0x66, 0x3E, 0x00],
        'H' => [0x66, 0x66, 0x66, 0x7E, 0x66, 0x66, 0x66, 0x00],
        'I' => [0x3C, 0x18, 0x18, 0x18, 0x18, 0x18, 0x3C, 0x00],
        'J' => [0x1E, 0x0C, 0x0C, 0x0C, 0x0C, 0x6C, 0x38, 0x00],
        'K' => [0x66, 0x6C, 0x78, 0x70, 0x78, 0x6C, 0x66, 0x00],
        'L' => [0x60, 0x60, 0x60, 0x60, 0x60, 0x60, 0x7E, 0x00],
        'M' => [0x63, 0x77, 0x7F, 0x6B, 0x63, 0x63, 0x63, 0x00],
        'N' => [0x66, 0x76, 0x7E, 0x7E, 0x6E, 0x66, 0x66, 0x00],
        'O' => [0x3C, 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x00],
        'P' => [0x7C, 0x66, 0x66, 0x7C, 0x60, 0x60, 0x60, 0x00],
        'Q' => [0x3C, 0x66, 0x66, 0x66, 0x6A, 0x6C, 0x36, 0x00],
        'R' => [0x7C, 0x66, 0x66, 0x7C, 0x6C, 0x66, 0x66, 0x00],
        'S' => [0x3C, 0x66, 0x60, 0x3C, 0x06, 0x66, 0x3C, 0x00],
        'T' => [0x7E, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x00],
        'U' => [0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x00],
        'V' => [0x66, 0x66, 0x66, 0x66, 0x66, 0x3C, 0x18, 0x00],
        'W' => [0x63, 0x63, 0x63, 0x6B, 0x7F, 0x77, 0x63, 0x00],
        'X' => [0x66, 0x66, 0x3C, 0x18, 0x3C, 0x66, 0x66, 0x00],
        'Y' => [0x66, 0x66, 0x66, 0x3C, 0x18, 0x18, 0x18, 0x00],
        'Z' => [0x7E, 0x06, 0x0C, 0x18, 0x30, 0x60, 0x7E, 0x00],
        '0' => [0x3C, 0x66, 0x6E, 0x76, 0x66, 0x66, 0x3C, 0x00],
        '1' => [0x18, 0x38, 0x18, 0x18, 0x18, 0x18, 0x7E, 0x00],
        '2' => [0x3C, 0x66, 0x06, 0x0C, 0x18, 0x30, 0x7E, 0x00],
        '3' => [0x3C, 0x66, 0x06, 0x1C, 0x06, 0x66, 0x3C, 0x00],
        '4' => [0x0C, 0x1C, 0x3C, 0x6C, 0x7E, 0x0C, 0x0C, 0x00],
        '5' => [0x7E, 0x60, 0x7C, 0x06, 0x06, 0x66, 0x3C, 0x00],
        '6' => [0x3C, 0x60, 0x60, 0x7C, 0x66, 0x66, 0x3C, 0x00],
        '7' => [0x7E, 0x06, 0x0C, 0x18, 0x18, 0x18, 0x18, 0x00],
        '8' => [0x3C, 0x66, 0x66, 0x3C, 0x66, 0x66, 0x3C, 0x00],
        '9' => [0x3C, 0x66, 0x66, 0x3E, 0x06, 0x06, 0x3C, 0x00],
        ' ' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x00],
        ':' => [0x00, 0x18, 0x18, 0x00, 0x00, 0x18, 0x18, 0x00],
        '/' => [0x02, 0x06, 0x0C, 0x18, 0x30, 0x60, 0x40, 0x00],
        '\\' => [0x40, 0x60, 0x30, 0x18, 0x0C, 0x06, 0x02, 0x00],
        '-' => [0x00, 0x00, 0x00, 0x7E, 0x00, 0x00, 0x00, 0x00],
        '_' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7E, 0x00],
        '(' => [0x0C, 0x18, 0x30, 0x30, 0x30, 0x18, 0x0C, 0x00],
        ')' => [0x30, 0x18, 0x0C, 0x0C, 0x0C, 0x18, 0x30, 0x00],
        '%' => [0x62, 0x64, 0x08, 0x10, 0x20, 0x4C, 0x8C, 0x00],
        '=' => [0x00, 0x00, 0x7E, 0x00, 0x7E, 0x00, 0x00, 0x00],
        '!' => [0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00],
        ',' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x18, 0x30],
        '#' => [0x24, 0x24, 0x7E, 0x24, 0x7E, 0x24, 0x24, 0x00],
        '+' => [0x00, 0x18, 0x18, 0x7E, 0x18, 0x18, 0x00, 0x00],
        '[' => [0x3C, 0x30, 0x30, 0x30, 0x30, 0x30, 0x3C, 0x00],
        ']' => [0x3C, 0x0C, 0x0C, 0x0C, 0x0C, 0x0C, 0x3C, 0x00],
        '>' => [0x00, 0x30, 0x18, 0x0C, 0x18, 0x30, 0x00, 0x00],
        '<' => [0x00, 0x0C, 0x18, 0x30, 0x18, 0x0C, 0x00, 0x00],
        '\'' => [0x18, 0x18, 0x30, 0x00, 0x00, 0x00, 0x00, 0x00],
        '?' => [0x3C, 0x66, 0x06, 0x0C, 0x18, 0x00, 0x18, 0x00],
        '*' => [0x00, 0x66, 0x3C, 0x7E, 0x3C, 0x66, 0x00, 0x00],
        '&' => [0x38, 0x6C, 0x38, 0x76, 0xDC, 0xCC, 0x76, 0x00],
        '@' => [0x3C, 0x66, 0x6E, 0x6A, 0x6E, 0x60, 0x3C, 0x00],
        '~' => [0x00, 0x00, 0x32, 0x7E, 0x4C, 0x00, 0x00, 0x00],
        '|' => [0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x18, 0x00],
        '$' => [0x18, 0x3E, 0x58, 0x3C, 0x1A, 0x7C, 0x18, 0x00],
        // Right-pointing triangle arrow
        '\x10' => [0x00, 0x10, 0x18, 0x1C, 0x1E, 0x1C, 0x18, 0x10],
        // Star
        '\x11' => [0x10, 0x10, 0x38, 0xFE, 0x38, 0x10, 0x10, 0x00],
        _ => [0x00; 8],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(confirm: bool) -> VkbInput {
        VkbInput {
            up: false,
            down: false,
            left: false,
            right: false,
            confirm,
            back: false,
            select: false,
            space: false,
            backspace: false,
            submit: false,
        }
    }

    #[test]
    fn search_keyboard_supports_wrap_navigation_typing_layout_toggle_and_submit() {
        let mut vkb = VirtualKeyboardState::default();
        vkb.open_with_mode(VkbMode::Search);
        let mut buf = String::new();

        // Start at (0, 0) = 'A' in Alpha1980s. Type 'A'.
        assert_eq!(vkb.char_at(vkb.row, vkb.col), Some('A'));
        assert_eq!(vkb.step(key(true), &mut buf), VkbOutcome::Edited);
        assert_eq!(buf, "A");

        // Left wraps from col 0 to col 9 ('J').
        let mut nav = key(false);
        nav.left = true;
        vkb.step(nav, &mut buf);
        assert_eq!((vkb.row, vkb.col), (0, 9));
        assert_eq!(vkb.step(key(true), &mut buf), VkbOutcome::Edited);
        assert_eq!(buf, "AJ");

        // Up from row 0 wraps to command row; Down wraps back to row 0.
        let mut up = key(false);
        up.up = true;
        vkb.step(up, &mut buf);
        assert_eq!(vkb.row, 4);

        let mut down = key(false);
        down.down = true;
        vkb.step(down, &mut buf);
        assert_eq!(vkb.row, 0);

        // Toggle layout to QWERTY with SELECT -> (1, 0) becomes 'Q'.
        let mut sel = key(false);
        sel.select = true;
        vkb.step(sel, &mut buf);
        assert_eq!(vkb.layout, VkbLayout::Qwerty1980s);
        assert_eq!(vkb.char_at(1, 0), Some('Q'));

        // Instant space (X) and rubout (B), then close when empty.
        let mut sp = key(false);
        sp.space = true;
        assert_eq!(vkb.step(sp, &mut buf), VkbOutcome::Edited);
        assert_eq!(buf, "AJ ");

        let mut back = key(false);
        back.back = true;
        assert_eq!(vkb.step(back, &mut buf), VkbOutcome::Edited);
        assert_eq!(vkb.step(back, &mut buf), VkbOutcome::Edited);
        assert_eq!(vkb.step(back, &mut buf), VkbOutcome::Edited);
        assert!(buf.is_empty());
        assert_eq!(vkb.step(back, &mut buf), VkbOutcome::Closed);
        assert!(!vkb.open);

        // Reopen and verify START submits immediately.
        vkb.open_with_mode(VkbMode::Search);
        let mut submit = key(false);
        submit.submit = true;
        assert_eq!(vkb.step(submit, &mut buf), VkbOutcome::Submitted);
        assert!(!vkb.open);
    }

    #[test]
    fn specialized_modes_enforce_character_sets_and_lengths() {
        let mut genie = VirtualKeyboardState::default();
        genie.open_with_mode(VkbMode::GameGenie);
        assert_eq!(genie.char_at(0, 0), Some('A'));
        assert_eq!(genie.char_at(1, 7), Some('Z'));
        let mut code = String::new();
        for _ in 0..10 {
            genie.step(key(true), &mut code);
        }
        assert_eq!(code.len(), 8);

        let mut port_vkb = VirtualKeyboardState::default();
        port_vkb.open_with_mode(VkbMode::NetplayPort);
        assert_eq!(port_vkb.char_at(0, 0), Some('0'));
        assert_eq!(port_vkb.char_at(1, 4), Some('9'));
        let mut port = String::new();
        for _ in 0..7 {
            port_vkb.step(key(true), &mut port);
        }
        assert_eq!(port, "00000");

        let mut addr_vkb = VirtualKeyboardState::default();
        addr_vkb.open_with_mode(VkbMode::NetplayAddr);
        assert_eq!(addr_vkb.char_at(1, 4), Some('.'));
        assert_eq!(addr_vkb.char_at(1, 5), Some(':'));
    }

    #[test]
    fn render_and_hit_test_stay_within_parent_bounds() {
        for mode in [
            VkbMode::Search,
            VkbMode::GameGenie,
            VkbMode::NetplayAddr,
            VkbMode::NetplayPort,
        ] {
            let mut vkb = VirtualKeyboardState::default();
            vkb.open_with_mode(mode);
            let mut fb = vec![0u32; 256 * 240];
            vkb.render(&mut fb, "TEST", Some(3));

            let geom = mode.geometry();
            // Center of first keycap hits (0, 0), center of Done hits last cmd col.
            let k0 = vkb.hit_test(geom.grid_x + geom.key_w / 2, geom.grid_y + geom.key_h / 2);
            assert_eq!(k0, Some((0, 0)));

            let &(dx0, dx1) = geom.cmd_spans.last().unwrap();
            let done_hit = vkb.hit_test((dx0 + dx1) / 2, geom.cmd_y + geom.cmd_h / 2);
            assert_eq!(done_hit, Some((geom.char_rows, geom.cmd_spans.len() - 1)));

            // Outside frame border (row 0 / row 29 / col 0) remains untouched 0!
            assert!(fb[..256 * 16].iter().all(|&p| p == 0));
            assert!(fb[232 * 256..].iter().all(|&p| p == 0));
            if mode == VkbMode::Search {
                for y in 0..240 {
                    assert!(fb[y * 256..y * 256 + 19].iter().all(|&p| p == 0));
                    assert!(fb[y * 256 + 237..y * 256 + 256].iter().all(|&p| p == 0));
                }
            }
        }
    }
}
