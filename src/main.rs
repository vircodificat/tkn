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

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Format a non-negative float as a fraction (or integer) string.
///
/// Allowed output forms (after reduction to lowest terms):
///   whole integer, 1/2, n/3, n/4, 1/5, 1/6, 1/7, 1/8, 1/9, k/10, 1/100
/// The fraction is always the smallest allowed value >= v (ceiling).
/// A zero result is only produced when v == 0.0; any positive v yields
/// at least 1/100.  Mixed numbers are used for values > 1 (e.g. "2 1/3").
fn fmt_frac(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }

    // Values greater than 1 are shown as a rounded integer.
    if v > 1.0 {
        return format!("{}", v.round() as i64);
    }

    let int_part = v.floor() as u64;
    let frac_part = v - int_part as f64;

    // Whole number (i.e. exactly 1)?
    if frac_part < 1e-9 {
        return format!("{}", int_part);
    }

    // For each allowed denominator compute ceil(frac_part * d) / d,
    // reduce to lowest terms, check the per-denominator numerator rule,
    // and keep the candidate with the smallest overshoot.
    let denoms: &[u64] = &[2, 3, 4, 5, 6, 7, 8, 9, 10, 100];

    let mut best_nr: u64 = 0;
    let mut best_dr: u64 = 0;
    let mut best_over = f64::INFINITY;

    for &d in denoms {
        let n_raw = (frac_part * d as f64).ceil() as u64;
        // n_raw is in [1, d]; if it equals d the fraction is 1 (handled below)
        let n_raw = n_raw.max(1);

        let g    = gcd(n_raw, d);
        let nr   = n_raw / g;
        let dr   = d     / g;

        // dr == 1 means the fraction rounds up to 1; skip it here —
        // we handle "round up to next integer" after the loop.
        let allowed = match dr {
            2   => nr == 1,   // only 1/2
            3   => true,      // any n/3
            4   => true,      // any n/4
            5   => nr == 1,   // only 1/5
            6   => nr == 1,   // only 1/6
            7   => nr == 1,   // only 1/7
            8   => nr == 1,   // only 1/8
            9   => nr == 1,   // only 1/9
            10  => true,      // any k/10
            100 => nr == 1,   // only 1/100
            _   => false,     // dr == 1 or unexpected reduction
        };
        if !allowed { continue; }

        let over = nr as f64 / dr as f64 - frac_part;
        if over < best_over - 1e-12 {
            best_over = over;
            best_nr   = nr;
            best_dr   = dr;
        }
    }

    // If no valid fraction was found (e.g. frac_part ≈ 0.99 forces all
    // denominators to round up to 1), round up to the next integer.
    if best_dr == 0 || 1.0 - frac_part < best_over - 1e-12 {
        return format!("{}", int_part + 1);
    }

    if int_part == 0 {
        format!("{}/{}", best_nr, best_dr)
    } else {
        format!("{} {}/{}", int_part, best_nr, best_dr)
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
    // Normalize: try the input as-is, then with a trailing 's' stripped or added,
    // so that singular forms like "page" / "paragraph" match their plural names.
    let src = UNITS.iter()
        .find(|u| {
            let s = input_unit.as_str();
            u.name == s
                || u.name == format!("{}s", s)
                || (s.ends_with('s') && u.name == &s[..s.len() - 1])
        })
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
            rows.push((dst.name, fmt_frac(amount), fmt_frac(amount), fmt_frac(amount)));
        } else {
            rows.push((dst.name, fmt_frac(low), fmt_frac(mid), fmt_frac(high)));
        }
    }

    // Compute column widths
    let mut w0 = "unit".len();
    let mut w1 = "low".len();
    let mut w2 = "avg".len();
    let mut w3 = "high".len();
    for (n, l, a, h) in &rows {
        w0 = w0.max(n.len());
        w1 = w1.max(l.len());
        w2 = w2.max(a.len());
        w3 = w3.max(h.len());
    }

    // Header
    println!("\x1b[1m{:w0$}    {:>w1$}    {:>w2$}    {:>w3$}\x1b[0m", "unit", "low", "avg", "high");
    // Dashes
    println!("{:-<w0$}    {:->w1$}    {:->w2$}    {:->w3$}", "", "", "", "");
    // Rows
    for (n, l, a, h) in &rows {
        println!("{:w0$}    {:>w1$}    {:>w2$}    {:>w3$}", n, l, a, h);
    }
}
