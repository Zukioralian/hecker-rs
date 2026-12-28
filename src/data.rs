
// ---------- widgets ----------
pub(crate) const KATA: &str = "ｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉ0123456789Z:=*+-<>|";
pub(crate) const CODE: &[&str] = &[
    "fn main() {", "    let mut buf = Vec::new();", "    for i in 0..n {",
    "        hash = blake3(&state);", "    }", "    spawn(async move {",
    "        loop { select! {", "            _ = tick() => render(),",
    "        } }", "    });", "}", "impl Widget for Matrix {",
    "    fn draw(&mut self, s: &mut Screen) {", "        self.cols.retain(|c| c.alive());",
    "    }", "}", "pub struct Panel { rect: Rect, kind: Kind }",
    "match msg { Msg::Key('q') => break, _ => {} }",
    "let addr = 0x7f00_0001u32;", "unsafe { ptr::read_volatile(p) }",
];
pub(crate) const LOGS: &[&str] = &[
    "kernel: [drm] fb0: switching to amdgpudrmfb", "systemd[1]: Started Daily Cleanup.",
    "sshd[812]: Accepted publickey for loth", "NetworkManager: dhcp4: state changed",
    "pipewire: quantum 1024 -> 512", "kernel: TCP: request_sock_TCP: Possible SYN flood",
    "journal: vacuumed 3.2M of archived journals", "dbus: Activating service org.freedesktop.portal",
    "kernel: nvme0n1: p1 p2 p3", "bluetoothd: Endpoint registered: sender=:1.42",
    "systemd-logind: New session 4 of user loth", "kernel: audit: type=1400 apparmor=DENIED",
    "wpa_supplicant: wlan0: CTRL-EVENT-CONNECTED", "kernel: usb 1-2: new high-speed device",
];
pub(crate) const MAN: &[&[&str]] = &[
    &["HOLLYWOOD(1)        User Commands        HOLLYWOOD(1)", "",
      "NAME", "       hollywood - fill your console with melodrama", "",
      "SYNOPSIS", "       hollywood [-s splits] [-d delay]", "",
      "DESCRIPTION", "       Splits the terminal into panes of genuine",
      "       technobabble, suitable for any geek melodrama.", "",
      "OPTIONS", "       -s splits   limit the number of panes",
      "       -d delay    seconds between rearrangements", "",
      "SEE ALSO", "       cmatrix(1), cbonsai(1), pipes.sh(1)"],
    &["CMATRIX(1)          User Commands          CMATRIX(1)", "",
      "NAME", "       cmatrix - simulates the display from The Matrix", "",
      "SYNOPSIS", "       cmatrix [-abBfhlsVx] [-u delay] [-C color]", "",
      "DESCRIPTION", "       Shows a scrolling screen of characters",
      "       resembling the display in the film.", "",
      "OPTIONS", "       -b  Bold characters on", "       -s  Screensaver mode"],
    &["HTOP(1)             User Commands             HTOP(1)", "",
      "NAME", "       htop - interactive process viewer", "",
      "SYNOPSIS", "       htop [options]", "",
      "DESCRIPTION", "       Displays a frequently updated list of",
      "       processes running on the computer.", "",
      "KEYS", "       F6  Sort by a column", "       F9  Kill a process"],
    &["TMUX(1)             User Commands             TMUX(1)", "",
      "NAME", "       tmux - terminal multiplexer", "",
      "SYNOPSIS", "       tmux [-2CDlNuvV] [-c shell-command]", "",
      "DESCRIPTION", "       Lets a number of terminals be created,",
      "       accessed and controlled from a single screen.", "",
      "SEE ALSO", "       screen(1), byobu(1)"],
];
pub(crate) const ERRNO: &[&str] = &[
    "1 EPERM Operation not permitted", "2 ENOENT No such file or directory",
    "5 EIO Input/output error", "9 EBADF Bad file descriptor",
    "11 EAGAIN Resource temporarily unavailable", "13 EACCES Permission denied",
    "22 EINVAL Invalid argument", "28 ENOSPC No space left on device",
    "32 EPIPE Broken pipe", "104 ECONNRESET Connection reset by peer",
    "110 ETIMEDOUT Connection timed out", "111 ECONNREFUSED Connection refused",
];

// 3x5 block font for figlet widget (words from the original list spirit)
pub(crate) fn glyph(c: char) -> [&'static str; 5] {
    match c {
        'A' => [" # ", "# #", "###", "# #", "# #"],
        'C' => [" ##", "#  ", "#  ", "#  ", " ##"],
        'D' => ["## ", "# #", "# #", "# #", "## "],
        'E' => ["###", "#  ", "## ", "#  ", "###"],
        'G' => [" ##", "#  ", "# #", "# #", " ##"],
        'H' => ["# #", "# #", "###", "# #", "# #"],
        'I' => ["###", " # ", " # ", " # ", "###"],
        'K' => ["# #", "# #", "## ", "# #", "# #"],
        'L' => ["#  ", "#  ", "#  ", "#  ", "###"],
        'M' => ["# #", "###", "###", "# #", "# #"],
        'N' => ["# #", "## #", "# ##", "# #", "# #"],
        'O' => [" # ", "# #", "# #", "# #", " # "],
        'P' => ["## ", "# #", "## ", "#  ", "#  "],
        'R' => ["## ", "# #", "## ", "# #", "# #"],
        'S' => [" ##", "#  ", " # ", "  #", "## "],
        'T' => ["###", " # ", " # ", " # ", " # "],
        'U' => ["# #", "# #", "# #", "# #", " # "],
        'W' => ["# #", "# #", "###", "###", "# #"],
        'Y' => ["# #", "# #", " # ", " # ", " # "],
        _ => ["   ", "   ", "   ", "   ", "   "],
    }
}
pub(crate) const FIGLET_WORDS: &[&str] = &["HACKED", "ACCESS", "GRANTED", "ROOT", "SYSTEM",
    "ONLINE", "KERNEL", "PASSWORD", "WELCOME", "HOLLYWOOD"];
pub(crate) const ART: &[&str] = &[
    r"        .-~~~~-._       _.-~~~~-.",
    r"      __|  /  \  |__ __|  /  \  |__",
    r"     /  | ( o  o )  X  ( o  o )  |  \",
    r"    |   |  \__/  |/ \|  \__/  |   |",
    r"     \  |   __   |   |   __   |  /",
    r"      \_|  /  \  |___|  /  \  |_/",
    r"        | |    |     | |    | |",
    r"        |_|    |_____|_|    |_|",
];
pub(crate) const MAP: &[&str] = &[
    r"        ___                         __  __   _        ",
    r"   __  /   \___    _    _    __    /  \/  \_/ \__     ",
    r"  /  \/        \__/ \__/ \__/  \__/            \___  ",
    r"  \__/  __    __/    \__/  \__/   __   __    __/     ",
    r"    \__/  \__/    __/    \__/    /  \_/  \__/        ",
    r"      \__/   \___/  \___/   \___/    \__/   \__     ",
    r"        \___/       \___/       \___/       \__/     ",
    r"          \__/        \__/        \__/        \__    ",
];

