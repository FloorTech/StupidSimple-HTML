use std::{
    collections::HashMap,
    fs,
    io::{self, Write},
    path::Path,
};

pub fn file_readparse(
    file_path: String,
    output_file_path: String,
    keep_comments: bool,
) -> io::Result<()> {
    let contents: String = fs::read_to_string(&file_path)?;
    let mut output: String = String::new();

    let parent_dir: std::path::PathBuf = Path::new(&file_path)
        .parent()
        .unwrap_or(Path::new("."))
        .to_path_buf();

    for line in contents.lines() {
        let trimmed: &str = line.trim();

        if trimmed.starts_with("<!--") && trimmed.ends_with("-->") && !keep_comments {
            continue;
        } else if trimmed.starts_with("<sshtml::") && trimmed.ends_with("/>") {
            tag_handle(trimmed, &mut output, keep_comments, &parent_dir);
        } else {
            output.push_str(trimmed);
            output.push('\n');
        }
    }

    let mut file: fs::File = fs::File::create(output_file_path)?;
    file.write_all(output.as_bytes())?;
    Ok(())
}

#[derive(serde::Deserialize)]
struct ScriptDef {
    r#type: String,
    src: String,
}

#[derive(serde::Deserialize)]
struct SshtmlHead {
    other_tags: Vec<String>,
    meta: HashMap<String, String>,
    styles: Vec<String>,
    scripts: Vec<ScriptDef>,
}

pub fn tag_handle(line: &str, output_string: &mut String, keep_comments: bool, parent_dir: &Path) {
    let tag_content: &str = line.trim_start_matches("<sshtml::").trim_end_matches("/>");
    let parts: Vec<&str> = tag_content.split_whitespace().collect();
    if parts.is_empty() {
        return;
    }

    match parts[0] {
        "head" => {
            let mut other_tags: Vec<String> = Vec::new();
            let mut meta: HashMap<String, String> = HashMap::new();
            meta.insert("description".to_string(), "".to_string());

            let mut styles: Vec<String> = Vec::new();
            let mut scripts: Vec<ScriptDef> = Vec::new();

            if parts.len() > 1 {
                let tag_content: String = parts[1..].join(" ");
                let parsed: SshtmlHead = serde_json::from_str::<SshtmlHead>(&tag_content)
                    .expect("Invalid StupidSimple HTML head tag format!");
                other_tags = parsed.other_tags;
                meta = parsed.meta;
                styles = parsed.styles;
                scripts = parsed.scripts;
            }

            let formatted_other_tags: Vec<String> = other_tags
                .iter()
                .map(|tag: &String| format!("    {}", tag))
                .collect();

            let styles_str: String = if !styles.is_empty() {
                format!(
                    "\n    <link rel=\"stylesheet\" href=\"{}\" />",
                    styles.join("\n")
                )
            } else {
                String::new()
            };
            let scripts_str: String = if !scripts.is_empty() {
                scripts
                    .iter()
                    .map(|script| {
                        format!(
                            "\n    <script type=\"{}\" src=\"{}\"></script>",
                            script.r#type, script.src
                        )
                    })
                    .collect::<Vec<String>>()
                    .join("")
            } else {
                String::new()
            };
            output_string.push_str(&format!(
                "<head>\n{}\n{}{}{}\n</head>\n",
                formatted_other_tags.join("\n"),
                meta.iter()
                    .map(|(k, v)| format!("    <meta name=\"{}\" content=\"{}\" />", k, v))
                    .collect::<Vec<String>>()
                    .join("\n"),
                styles_str,
                scripts_str
            ));
            output_string.push('\n');
        }
        "component" => {
            if parts.len() > 1 {
                let relative_path: String = parts[1..].join(" ");
                let component_sshtml_path: std::path::PathBuf = parent_dir.join(&relative_path);
                if let Err(err) = file_readparse(
                    component_sshtml_path.to_string_lossy().to_string(),
                    component_sshtml_path
                        .with_extension("html")
                        .to_string_lossy()
                        .to_string(),
                    keep_comments,
                ) {
                    eprintln!(
                        "Could not parse the component at {}! {}",
                        relative_path, err
                    );
                    return;
                }

                let component_html_path: std::path::PathBuf =
                    component_sshtml_path.with_extension("html");
                match fs::read_to_string(&component_html_path) {
                    Ok(content) => output_string.push_str(&content),
                    Err(err) => eprintln!(
                        "Could not read the component at {}! {}",
                        component_html_path.display(),
                        err
                    ),
                }
            }
        }
        _ => {
            output_string.push_str(line);
            output_string.push('\n');
        }
    }
}
