use std::env;
use std::process;
use kao_milk_dna::{dna_to_gnit4, gnit4_to_dna, dna_complement, dna_base_counts};

fn print_usage() {
    eprintln!("usage:");
    eprintln!("  kao-milk-dna encode <dna_seq>");
    eprintln!("  kao-milk-dna decode <gnit4_seq>");
    eprintln!("  kao-milk-dna comp <dna_seq>");
    eprintln!("  kao-milk-dna counts <dna_seq>");
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        let sample = "gggggggg";
        let enc = dna_to_gnit4(sample).unwrap();
        let dec = gnit4_to_dna(&enc).unwrap();
        let comp = dna_complement("acgt").unwrap();
        let counts = dna_base_counts("aaccggtt").unwrap();

        println!("sample dna: {} -> gnit4: {} -> decoded: {}", sample, enc, dec);
        println!("complement(acgt): {}", comp);
        println!("counts(aaccggtt) [a, c, g, t]: {:?}", counts);
        return;
    }

    if args.len() != 3 {
        print_usage();
        process::exit(1);
    }

    let cmd = args[1].as_str();
    let input = args[2].as_str();

    match cmd {
        "encode" => match dna_to_gnit4(input) {
            Ok(res) => println!("{}", res),
            Err(e) => {
                eprintln!("error: {}", e);
                process::exit(1);
            }
        },
        "decode" => match gnit4_to_dna(input) {
            Ok(res) => println!("{}", res),
            Err(e) => {
                eprintln!("error: {}", e);
                process::exit(1);
            }
        },
        "comp" => match dna_complement(input) {
            Ok(res) => println!("{}", res),
            Err(e) => {
                eprintln!("error: {}", e);
                process::exit(1);
            }
        },
        "counts" => match dna_base_counts(input) {
            Ok(c) => println!("a:{} c:{} g:{} t:{}", c[0], c[1], c[2], c[3]),
            Err(e) => {
                eprintln!("error: {}", e);
                process::exit(1);
            }
        },
        _ => {
            print_usage();
            process::exit(1);
        }
    }
}
