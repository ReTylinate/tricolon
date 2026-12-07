//! L/R → W filter that never touches escape sequences.

/// Map `L l R r` to `W w` outside CSI, OSC, DCS, APC, PM and two-byte escapes.
pub fn filt(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(match c {
                'L' => 'W',
                'l' => 'w',
                'R' => 'W',
                'r' => 'w',
                other => other,
            });
            continue;
        }
        out.push(c);
        match chars.peek().copied() {
            Some('[') => {
                out.push(chars.next().unwrap());
                // CSI: parameters until a final byte 0x40..=0x7e.
                for c in chars.by_ref() {
                    out.push(c);
                    if ('\x40'..='\x7e').contains(&c) {
                        break;
                    }
                }
            }
            Some(']') => {
                out.push(chars.next().unwrap());
                // OSC: until BEL or ST.
                let mut prev = '\0';
                for c in chars.by_ref() {
                    out.push(c);
                    if c == '\x07' || (prev == '\x1b' && c == '\\') {
                        break;
                    }
                    prev = c;
                }
            }
            Some('P') | Some('_') | Some('^') => {
                out.push(chars.next().unwrap());
                let mut prev = '\0';
                for c in chars.by_ref() {
                    out.push(c);
                    if prev == '\x1b' && c == '\\' {
                        break;
                    }
                    prev = c;
                }
            }
            Some(_) => {
                // Two-byte escape (e.g. ESC ( B).
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            }
            None => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::filt;

    #[test]
    fn maps_plain_text() {
        assert_eq!(filt("Hello World"), "Hewwo Wowwd");
        assert_eq!(filt("read"), "wead");
        assert_eq!(filt("LOL"), "WOW");
    }

    #[test]
    fn keeps_sgr_intact() {
        assert_eq!(filt("\x1b[1;31mRed\x1b[0m"), "\x1b[1;31mWed\x1b[0m");
    }

    #[test]
    fn keeps_osc8_hyperlink() {
        let link = "see \x1b]8;;https://example.com/Real\x1b\\link\x1b]8;;\x1b\\ now";
        assert_eq!(
            filt(link),
            "see \x1b]8;;https://example.com/Real\x1b\\wink\x1b]8;;\x1b\\ now"
        );
    }

    #[test]
    fn keeps_osc_bel_and_two_byte() {
        // OSC payload (window title) is not visible text, so it stays as-is.
        assert_eq!(filt("\x1b]0;Title\x07ok"), "\x1b]0;Title\x07ok");
        assert_eq!(filt("\x1b(BLeft"), "\x1b(BWeft");
    }

    #[test]
    fn utf8_preserved() {
        assert_eq!(filt("cat → fish"), "cat → fish");
    }
}
