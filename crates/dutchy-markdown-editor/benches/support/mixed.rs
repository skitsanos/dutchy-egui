//! Each sample includes all four structures, with one dominant block.
pub const CASES: [&str; 4] = ["paragraph", "code", "list", "table"];

pub fn sample(case: &str) -> String {
    use std::fmt::Write as _;
    let mut text = format!("# Crossing · {case}\n\nField notes from the **morning** ferry.\n\n");
    let end = "\n\n1. Check the route\n   - [ ] Bell\n2. Save\n\n| Stop | Time |\n| :--- | ---: |\n| Pier | 08:15 |\n\n```rust\nlet done = true;\n```\n\n## End of crossing\n\nFinal notes. ";
    let (start, close) = match case {
        "paragraph" => ("", ""),
        "code" => ("```rust\n", "```"),
        "list" => ("", ""),
        "table" => ("| Crossing | Stop | Time |\n| ---: | :--- | ---: |\n", ""),
        _ => unreachable!(),
    };
    text.push_str(start);
    for i in 1.. {
        let before = text.len();
        match case {
            "paragraph" => write!(text, "Café stop {i} on the **east** shore. "),
            "code" => writeln!(text, "let crossing_{i} = \"Café **east**\";"),
            "list" => {
                let pad = " ".repeat(i.to_string().len() + 2);
                writeln!(text, "{i}. Café trip\n{pad}Stop here\n{pad}- [ ] Bell {i}")
            }
            _ => writeln!(text, "| {i} | Café **east** | 08:15 |"),
        }
        .unwrap();
        if text.len() + close.len() + end.len() > 200_000 {
            text.truncate(before);
            break;
        }
    }
    text.push_str(close);
    text.push_str(end);
    text.push_str(&"x".repeat(200_000 - text.len()));
    text
}
