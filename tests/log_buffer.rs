extern crate log_buffer;

use std::fmt::Write;
use log_buffer::LogBuffer;

#[test]
fn basic() {
    let mut storage = [0; 16];
    let mut buffer = LogBuffer::new(&mut storage);

    assert_eq!(buffer.is_empty(), true);
    assert_eq!(buffer.extract(), "");
    assert_eq!(buffer.is_empty(), true);

    write!(buffer, "foo").unwrap();
    assert_eq!(buffer.is_empty(), false);
    assert_eq!(buffer.extract(), "foo");
    assert_eq!(buffer.is_empty(), false);

    write!(buffer, "bar").unwrap();
    assert_eq!(buffer.extract(), "foobar");

    write!(buffer, "verylongthing").unwrap();
    assert_eq!(buffer.is_empty(), false);
    assert_eq!(buffer.extract(), "barverylongthing");
    assert_eq!(buffer.is_empty(), false);

    buffer.clear();
    assert_eq!(buffer.is_empty(), true);
}

#[test]
fn exhaustive() {
    for i in 0..17 {
        let mut storage = [0; 16];
        let mut buffer = LogBuffer::new(&mut storage);

        for _ in 0..i { write!(buffer, "x").unwrap() }
        write!(buffer, "abcdefghijklmnop").unwrap();
        assert_eq!(buffer.extract(), "abcdefghijklmnop");
    }
}

#[test]
fn cut_off_utf8() {
    let mut storage = [0; 16];
    let mut buffer = LogBuffer::new(&mut storage);

    // two code units
    write!(buffer, "ййййййййa").unwrap();
    assert_eq!(buffer.extract(), "йййййййa");

    // three code units
    write!(buffer, "ああああああa").unwrap();
    assert_eq!(buffer.extract(), "あああああa");

    // four code units
    write!(buffer, "😊😊😊😊a").unwrap();
    assert_eq!(buffer.extract(), "😊😊😊a");
}

#[test]
fn lines() {
    let mut storage = [0; 16];
    let mut buffer = LogBuffer::new(&mut storage);

    assert_eq!(buffer.extract(), "");

    write!(buffer, "\n1,hoge\n").unwrap();
    assert_eq!(buffer.extract_lines().collect::<Vec<&str>>(),
               vec!["1,hoge"]);

    write!(buffer, "2,fuga\n").unwrap();
    write!(buffer, "3,piyo\n").unwrap();
    assert_eq!(buffer.extract_lines().collect::<Vec<_>>(),
               vec!["2,fuga", "3,piyo"]);
}

#[test]
fn bulk_write_parity_with_byte_ring() {
    fn ref_write(buf: &mut [u8], pos: &mut usize, s: &str) {
        for &b in s.as_bytes() {
            buf[*pos] = b;
            *pos = (*pos + 1) % buf.len();
        }
    }

    for cap in 1usize..=25 {
        for start in 0..cap {
            for msg_len in [0, 1, 2, cap.saturating_sub(1), cap, cap + 1, cap * 2 + 3].iter().cloned() {
                let mut lb = LogBuffer::new(vec![0u8; cap]);
                let mut ref_buf = vec![0xffu8; cap];
                let mut ref_pos = 0usize;

                let prefix: String = (0..start).map(|i| (b'A' + (i % 26) as u8) as char).collect();
                lb.write_str(&prefix).unwrap();
                ref_write(&mut ref_buf, &mut ref_pos, &prefix);

                let msg: String = (0..msg_len).map(|i| (b'a' + (i % 26) as u8) as char).collect();
                lb.write_str(&msg).unwrap();
                ref_write(&mut ref_buf, &mut ref_pos, &msg);

                // Write a second small chunk to verify post-write cursor position matches too.
                let suffix = "Z";
                lb.write_str(suffix).unwrap();
                ref_write(&mut ref_buf, &mut ref_pos, suffix);

                ref_buf.rotate_left(ref_pos);
                let expected = match ref_buf.iter().position(|&b| b != 0xff) {
                    Some(i) => std::str::from_utf8(&ref_buf[i..]).unwrap(),
                    None => "",
                };
                assert_eq!(lb.extract(), expected, "cap={} start={} msg_len={}", cap, start, msg_len);
            }
        }
    }
}

#[test]
fn empty_write_and_trailing_newline() {
    let mut empty_buf = LogBuffer::new([0u8; 0]);
    assert!(empty_buf.is_empty());
    empty_buf.write_str("").unwrap();
    assert_eq!(empty_buf.extract(), "");
    assert_eq!(empty_buf.extract_lines().collect::<Vec<_>>(), Vec::<&str>::new());

    let mut lb = LogBuffer::new([0u8; 4]);
    write!(lb, "abc\n").unwrap();
    assert_eq!(lb.extract_lines().collect::<Vec<_>>(), Vec::<&str>::new());

    let mut lb2 = LogBuffer::new([0u8; 1]);
    write!(lb2, "\n").unwrap();
    assert_eq!(lb2.extract_lines().collect::<Vec<_>>(), Vec::<&str>::new());
}
