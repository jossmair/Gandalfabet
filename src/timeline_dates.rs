//! Dates accepted by the proportional school timeline, without guessing free prose.
fn roman(s: &str) -> Option<i32> {
    let mut total = 0;
    let mut last = 0;
    let mut n = 0;
    for c in s.chars().rev() {
        let v = match c {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            'M' => 1000,
            _ => return None,
        };
        total += if v < last { -v } else { v };
        last = v;
        n += 1;
    }
    if n > 0 && total > 0 && total <= 100 {
        Some(total)
    } else {
        None
    }
}
pub fn period(text: &str) -> Result<(f64, f64), String> {
    if text.len() > 200 {
        return Err("Date trop longue".into());
    }
    let raw = text
        .trim()
        .to_lowercase()
        .replace('−', "-")
        .replace(['–', '—'], "-");
    let bc = raw.contains("av") || raw.contains("avant");
    let s = raw
        .replace("av. j.-c.", "")
        .replace("av. j-c", "")
        .replace("avant jésus-christ", "")
        .replace("av jc", "")
        .replace("apr. j.-c.", "")
        .trim()
        .to_owned();
    if s.contains("siècle") || s.contains("siecle") {
        let token = s.split_whitespace().next().unwrap_or("");
        let digits: String = token.chars().take_while(char::is_ascii_digit).collect();
        let n = if digits.is_empty() {
            let r: String = token
                .to_uppercase()
                .chars()
                .take_while(|c| "IVXLCDM".contains(*c))
                .collect();
            roman(&r)
        } else {
            digits.parse::<i32>().ok()
        }
        .filter(|n| (1..=100).contains(n))
        .ok_or("Siècle non reconnu : utilise par exemple XVe siècle.")?;
        return Ok(if bc {
            (-(n * 100) as f64, -((n - 1) * 100 + 1) as f64)
        } else {
            (((n - 1) * 100 + 1) as f64, (n * 100) as f64)
        });
    }
    let s = s.trim_start_matches("vers ").trim();
    let year = |v: &str| -> Result<f64, String> {
        let n = v.trim().parse::<i32>().map_err(|_| {
            "Date non reconnue : 1789, 476-1492, XVe siècle, 44 av. J.-C.".to_string()
        })?;
        if n == 0 || n.unsigned_abs() > 100_000 {
            return Err("Utilise une année entre -100000 et 100000, sans année zéro.".into());
        }
        Ok(if bc {
            -(n.unsigned_abs() as f64)
        } else {
            n as f64
        })
    };
    if let Some((a, b)) = s
        .char_indices()
        .find(|(i, c)| *i > 0 && *c == '-')
        .map(|(i, _)| (&s[..i], &s[i + 1..]))
    {
        let (a, b) = (year(a)?, year(b)?);
        return Ok((a.min(b), a.max(b)));
    }
    let y = year(s)?;
    Ok((y, y))
}
