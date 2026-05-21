/// Convierte un monto numérico a palabras en español colombiano.
/// Ejemplo: 2_500_000.50 → "DOS MILLONES QUINIENTOS MIL PESOS 50/100 M/CTE"
pub fn to_words(amount: f64) -> String {
    let integer_part = amount.floor() as u64;
    let cents = ((amount - amount.floor()) * 100.0).round() as u64;

    let words = integer_to_words(integer_part);
    format!(
        "{} PESOS {}/100 M/CTE",
        words.to_uppercase(),
        cents
    )
}

fn integer_to_words(n: u64) -> String {
    if n == 0 {
        return "cero".to_string();
    }

    if n == 1_000_000_000 {
        return "mil millones".to_string();
    }
    if n > 1_000_000_000 {
        let b = n / 1_000_000_000;
        let r = n % 1_000_000_000;
        let rest = if r > 0 { format!(" {}", integer_to_words(r)) } else { String::new() };
        return format!("{} mil millones{}", integer_to_words(b), rest);
    }

    if n >= 1_000_000 {
        let m = n / 1_000_000;
        let r = n % 1_000_000;
        let rest = if r > 0 { format!(" {}", integer_to_words(r)) } else { String::new() };
        let label = if m == 1 { "un millón".to_string() } else { format!("{} millones", integer_to_words(m)) };
        return format!("{}{}", label, rest);
    }

    if n >= 1_000 {
        let t = n / 1_000;
        let r = n % 1_000;
        let rest = if r > 0 { format!(" {}", integer_to_words(r)) } else { String::new() };
        let prefix = if t == 1 { "mil".to_string() } else { format!("{} mil", integer_to_words(t)) };
        return format!("{}{}", prefix, rest);
    }

    if n >= 100 {
        let c = n / 100;
        let r = n % 100;
        let rest = if r > 0 { format!(" {}", integer_to_words(r)) } else { String::new() };
        let centena = match c {
            1 => if r == 0 { "cien".to_string() } else { "ciento".to_string() },
            2 => "doscientos".to_string(),
            3 => "trescientos".to_string(),
            4 => "cuatrocientos".to_string(),
            5 => "quinientos".to_string(),
            6 => "seiscientos".to_string(),
            7 => "setecientos".to_string(),
            8 => "ochocientos".to_string(),
            9 => "novecientos".to_string(),
            _ => unreachable!(),
        };
        return format!("{}{}", centena, rest);
    }

    // 1–99
    match n {
        1  => "uno",
        2  => "dos",
        3  => "tres",
        4  => "cuatro",
        5  => "cinco",
        6  => "seis",
        7  => "siete",
        8  => "ocho",
        9  => "nueve",
        10 => "diez",
        11 => "once",
        12 => "doce",
        13 => "trece",
        14 => "catorce",
        15 => "quince",
        16 => "dieciséis",
        17 => "diecisiete",
        18 => "dieciocho",
        19 => "diecinueve",
        20 => "veinte",
        21 => "veintiuno",
        22 => "veintidós",
        23 => "veintitrés",
        24 => "veinticuatro",
        25 => "veinticinco",
        26 => "veintiséis",
        27 => "veintisiete",
        28 => "veintiocho",
        29 => "veintinueve",
        30 => "treinta",
        40 => "cuarenta",
        50 => "cincuenta",
        60 => "sesenta",
        70 => "setenta",
        80 => "ochenta",
        90 => "noventa",
        _ => {
            let dec = (n / 10) * 10;
            let uni = n % 10;
            let dec_word = integer_to_words(dec);
            let uni_word = integer_to_words(uni);
            return format!("{} y {}", dec_word, uni_word);
        }
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_amounts() {
        assert_eq!(
            to_words(1_000_000.0),
            "UN MILLÓN PESOS 0/100 M/CTE"
        );
        assert_eq!(
            to_words(2_500_000.50),
            "DOS MILLONES QUINIENTOS MIL PESOS 50/100 M/CTE"
        );
        assert_eq!(
            to_words(150_000.0),
            "CIENTO CINCUENTA MIL PESOS 0/100 M/CTE"
        );
    }
}
