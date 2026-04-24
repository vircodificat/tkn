use std::env;

struct Unit {
    name: &'static str,
    low: f64,
    mid: f64,
    high: f64,
}

const UNITS: &[Unit] = &[
    Unit { name: "tokens",     low: 0.60,  mid: 0.75,  high: 0.90  },
    Unit { name: "words",      low: 1.00,  mid: 1.00,  high: 1.00  },
    Unit { name: "bytes",      low: 0.15,  mid: 0.20,  high: 0.25  },
    Unit { name: "sentences",  low: 10.0,  mid: 15.0,  high: 20.0  },
    Unit { name: "paragraphs", low: 50.0,  mid: 75.0,  high: 100.0 },
    Unit { name: "pages",      low: 300.0, mid: 500.0, high: 700.0 },
];

fn fmt_num(v: f64) -> String {
    let rounded = v.round();
    if (v - rounded).abs() < 1e-6 {
        format!("{}   ", rounded as i64)
    } else {
        format!("{:.2}", v)
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: tkn <number> <unit>");
        std::process::exit(1);
    }

    let amount: f64 = args[1].parse().unwrap_or_else(|_| {
        eprintln!("Invalid number: {}", args[1]);
        std::process::exit(1);
    });

    let input_unit = &args[2];
    let src = UNITS.iter()
        .find(|u| u.name == input_unit)
        .unwrap_or_else(|| {
            eprintln!("Unknown unit: {}", input_unit);
            std::process::exit(1);
        });

    let words_low = amount * src.low;
    let words_mid = amount * src.mid;
    let words_high = amount * src.high;

    // Pre-compute all rows
    let mut rows: Vec<(&'static str, String, String, String)> = Vec::new();
    for dst in UNITS {
        let low = words_low / dst.high;
        let mid = words_mid / dst.mid;
        let high = words_high / dst.low;
        if dst.name == src.name {
            rows.push((dst.name, fmt_num(amount), fmt_num(amount), fmt_num(amount)));
        } else {
            rows.push((dst.name, fmt_num(low), fmt_num(mid), fmt_num(high)));
        }
    }

    // Compute column widths
    let mut w0 = "unit".len();
    let mut w1 = "low   ".len();
    let mut w2 = "avg   ".len();
    let mut w3 = "high  ".len();
    for (n, l, a, h) in &rows {
        w0 = w0.max(n.len());
        w1 = w1.max(l.len());
        w2 = w2.max(a.len());
        w3 = w3.max(h.len());
    }

    // Header
    println!("\x1b[1m{:w0$} {:>w1$} {:>w2$} {:>w3$}\x1b[0m", "unit", "low   ", "avg   ", "high  ");
    // Dashes
    println!("{:-<w0$} {:->w1$} {:->w2$} {:->w3$}", "", "", "", "");
    // Rows
    for (n, l, a, h) in &rows {
        println!("{:w0$} {:>w1$} {:>w2$} {:>w3$}", n, l, a, h);
    }
}
