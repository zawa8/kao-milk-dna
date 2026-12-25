const glyphs: &[u8; 16] = b"0123456789lyvwpf";

fn base_to_bits(b: u8) -> Option<u8> {
    match b {
        b'a' | b'A' => Some(0b00),
        b'c' | b'C' => Some(0b01),
        b'g' | b'G' => Some(0b10),
        b't' | b'T' => Some(0b11),
        _ => None,
    }
}

fn bits_to_base(bits: u8) -> u8 {
    match bits & 0b11 {
        0b00 => b'a',
        0b01 => b'c',
        0b10 => b'g',
        0b11 => b't',
        _ => b'n',
    }
}

fn glyph_to_nibble(g: u8) -> Option<u8> {
    match g {
        b'0'..=b'9' => Some(g - b'0'),
        b'l' | b'L' => Some(10),
        b'y' | b'Y' => Some(11),
        b'v' | b'V' => Some(12),
        b'w' | b'W' => Some(13),
        b'p' | b'P' => Some(14),
        b'f' | b'F' => Some(15),
        _ => None,
    }
}

pub fn dna_to_gnit4(dna: &str) -> Result<String, &'static str> {
    let bytes = dna.as_bytes();
    if bytes.len() % 2 != 0 {
        return Err("dna length must be even to pack 2 bases per glyph");
    }

    let mut out = String::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        let hi = base_to_bits(pair[0]).ok_or("invalid dna base")?;
        let lo = base_to_bits(pair[1]).ok_or("invalid dna base")?;
        let idx = ((hi << 2) | lo) as usize;
        out.push(glyphs[idx] as char);
    }
    Ok(out)
}

pub fn gnit4_to_dna(encoded: &str) -> Result<String, &'static str> {
    let mut out = String::with_capacity(encoded.len() * 2);
    for &b in encoded.as_bytes() {
        let nibble = glyph_to_nibble(b).ok_or("invalid gnit4 glyph")?;
        out.push(bits_to_base(nibble >> 2) as char);
        out.push(bits_to_base(nibble & 0b11) as char);
    }
    Ok(out)
}

pub fn dna_complement(dna: &str) -> Result<String, &'static str> {
    let mut out = String::with_capacity(dna.len());
    for &b in dna.as_bytes() {
        let bits = base_to_bits(b).ok_or("invalid dna base")?;
        out.push(bits_to_base(!bits) as char);
    }
    Ok(out)
}

pub fn dna_base_counts(dna: &str) -> Result<[usize; 4], &'static str> {
    let mut counts = [0usize; 4];
    for &b in dna.as_bytes() {
        let idx = base_to_bits(b).ok_or("invalid dna base")? as usize;
        counts[idx] += 1;
    }
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gggggggg_to_llll() {
        assert_eq!(dna_to_gnit4("gggggggg").unwrap(), "llll");
        assert_eq!(gnit4_to_dna("llll").unwrap(), "gggggggg");
    }

    #[test]
    fn test_complement_and_counts() {
        assert_eq!(dna_complement("acgt").unwrap(), "tgca");
        assert_eq!(dna_base_counts("aaccggtt").unwrap(), [2, 2, 2, 2]);
    }
}
