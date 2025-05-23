use std::env;
use std::fmt::Write as _;
use std::io::{stdin, stdout, BufWriter, Read as _, Write};

const fn character_for_byte(byte: u8) -> char {
	match byte {
		b'\0' => '⋄',
		b'\t' => '␣',
		b'\n' => '⏎',
		b'\r' => '␍',
		b' ' => ' ',
		_ if byte.is_ascii_graphic() => byte as char,
		_ if byte.is_ascii() => '•',
		0xFF => '╳',
		_ => '×',
	}
}

fn byte_as_hex(byte: u8) -> &'static str {
	const LOOK_UP_TABLE: &str = "000102030405060708090A0B0C0D0E0F101112131415161718191A1B1C1D1E1F202122232425262728292A2B2C2D2E2F303132333435363738393A3B3C3D3E3F404142434445464748494A4B4C4D4E4F505152535455565758595A5B5C5D5E5F606162636465666768696A6B6C6D6E6F707172737475767778797A7B7C7D7E7F808182838485868788898A8B8C8D8E8F909192939495969798999A9B9C9D9E9FA0A1A2A3A4A5A6A7A8A9AAABACADAEAFB0B1B2B3B4B5B6B7B8B9BABBBCBDBEBFC0C1C2C3C4C5C6C7C8C9CACBCCCDCECFD0D1D2D3D4D5D6D7D8D9DADBDCDDDEDFE0E1E2E3E4E5E6E7E8E9EAEBECEDEEEFF0F1F2F3F4F5F6F7F8F9FAFBFCFDFEFF";
	
	&LOOK_UP_TABLE[(byte as usize * 2)..][..2]
}

fn main() {
	let reverse_mode = env::args().nth(1) == Some("--revert".to_owned());
	
	if reverse_mode {
		revert_hex();
	} else {
		view_hex();
	}
}

fn view_hex() {
	let mut data = Vec::new();
	stdin().read_to_end(&mut data).unwrap();
	
	let mut buffer = String::new();
	let mut chunks = data.chunks_exact(0x10);
	let chunk_count = chunks.len();
	
	for (chunk_index, chunk) in chunks.by_ref().enumerate() {
		_ = write!(buffer, "{:08x}  ", chunk_index * 0x10);
		
		for word in chunk.chunks_exact(4) {
			for byte in word {
				buffer.push_str(byte_as_hex(*byte));
				buffer.push(' ');
			}
			buffer.push(' ');
		}
		
		for byte in chunk {
			buffer.push(character_for_byte(*byte))
		}
		
		buffer.push('\n');
	}
	
	let tail = chunks.remainder();
	if !tail.is_empty() {
		_ = write!(buffer, "{:08x}  ", chunk_count * 0x10);
		
		for word in tail.chunks(4) {
			for byte in word {
				buffer.push_str(byte_as_hex(*byte));
				buffer.push(' ');
			}
			buffer.push(' ');
		}
		
		let remaining_bytes = 16 - tail.len();
		let padding = remaining_bytes * 3 + remaining_bytes / 4;
		for _ in 0..padding {
			buffer.push(' ');
		}
		
		for byte in tail {
			buffer.push(character_for_byte(*byte))
		}
		
		buffer.push('\n');
	}
	
	print!("{buffer}");
}

fn revert_hex() {
	let mut stdout = BufWriter::new(stdout());
	
	let mut raw_data = Vec::new();
	stdin().read_to_end(&mut raw_data).unwrap();
	let data = String::from_utf8_lossy(&raw_data);
	
	let mut lines = data.lines();
	let tail = lines.next_back();
	
	for line in lines {
		let bytes = line.split_whitespace().skip(1).take(16);
		
		for byte in bytes {
			stdout.write_all(&[parse_hex_byte(byte)]).unwrap();
		}
	}
	
	let Some(tail) = tail else { return };
	
	tail
		.split("  ")
		.skip(1)
		.take_while(|x| !x.is_empty())
		.take(4)
		.flat_map(|x| x.split(" "))
		.map(parse_hex_byte)
		.for_each(|x| stdout.write_all(&[x]).unwrap())
}

fn parse_hex_byte(byte: &str) -> u8 {
	match u8::from_str_radix(byte, 16) {
		Ok(byte) => byte,
		Err(_) => panic!("invalid byte: {byte}")
	}
}
