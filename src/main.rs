use std::process::exit;

#[derive(Debug)]
enum FileSize {
    Bytes(u64),
    Kilobytes(f64),
    Megabytes(f64),
    Gigabytes(f64),
}

impl FileSize {
    fn from_args(args: Args) -> Option<Self> {
        match args.unit.as_str() {
            "b" => Some(FileSize::Bytes(args.num as u64)),
            "kb" => Some(FileSize::Kilobytes(args.num)),
            "mb" => Some(FileSize::Megabytes(args.num)),
            "gb" => Some(FileSize::Gigabytes(args.num)),
            _ => None,
        }
    }

    fn format_size(&self) -> String {
        match self {
            FileSize::Bytes(bytes) => format!("{} bytes", bytes),
            FileSize::Kilobytes(kb) => format!("{:.2} KB", kb),
            FileSize::Megabytes(mb) => format!("{:.2} MB", mb),
            FileSize::Gigabytes(gb) => format!("{:.2} GB", gb),
        }
    }
}

//fn format_size(size: u64) -> String {
//    let filesize = match size {
//        0..=999 => FileSize::Bytes(size),
//        1000..=999_999 => FileSize::Kilobytes(size as f64 / 1000.0),
//        1_000_000..=999_999_999 => FileSize::Megabytes(size as f64 / 1_000_000.0),
//        _ => FileSize::Gigabytes(size as f64 / 1_000_000_000.0),
//    };
//
//    match filesize {
//        FileSize::Bytes(bytes) => format!("{} bytes", bytes),
//        FileSize::Kilobytes(kb) => format!("{:.2} KB", kb),
//        FileSize::Megabytes(mb) => format!("{:.2} MB", mb),
//        FileSize::Gigabytes(gb) => format!("{:.2} GB", gb),
//    }
//}

struct Args {
    num: f64,
    unit: String,
}

impl Args {
    fn from_args(args: &[String]) -> Option<Self> {
        if args.len() != 2 {
            println!(
                "Two arguments are required. A number and units (b, kb, mb, gb). You provided {}: {:?}",
                args.len(),
                args
            );
            return None;
        }
        let num: f64 = args[0].parse().unwrap_or(0.0);
        let unit = args[1].to_lowercase();
        Some(Args { num, unit })
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let args = match Args::from_args(&args[1..]) {
        Some(args) => args,
        None => {
            exit(1);
        }
    };

    match FileSize::from_args(args) {
        Some(file_size) => {
            println!("{}", file_size.format_size());
            println!("{:?}", file_size);
        }
        None => {
            println!("Invalid unit provided. Use b, kb, mb, or gb.");
            exit(1);
        }
    }
}
