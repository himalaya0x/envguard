use std::collections::HashMap;
use std::env;
use std::fs;
use std::process;

/// Represents a variable definition from the schema.
struct VarDef {
    name: String,
    required: bool,
    default: Option<String>,
    pattern: Option<String>,
    values: Vec<String>,
    var_type: Option<String>,
    min_length: Option<usize>,
}

/// Parsed schema from TOML file.
struct Schema {
    vars: Vec<VarDef>,
}

fn parse_schema(path: &str) -> Schema {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error reading {}: {}", path, e);
            process::exit(1);
        }
    };

    // Simple TOML-like parser for [vars.NAME] sections
    let mut vars = Vec::new();
    let mut current: Option<VarDef> = None;

    for line in content.lines() {
        let line = line.trim();

        if line.starts_with("[vars.") && line.ends_with(']') {
            if let Some(var) = current.take() {
                vars.push(var);
            }
            let name = line
                .trim_start_matches("[vars.")
                .trim_end_matches(']')
                .to_string();
            current = Some(VarDef {
                name,
                required: false,
                default: None,
                pattern: None,
                values: Vec::new(),
                var_type: None,
                min_length: None,
            });
        } else if let Some(ref mut var) = current {
            if let Some((key, val)) = line.split_once('=') {
                let key = key.trim();
                let val = val.trim().trim_matches('"');
                match key {
                    "required" => var.required = val == "true",
                    "default" => var.default = Some(val.to_string()),
                    "pattern" => var.pattern = Some(val.to_string()),
                    "type" => var.var_type = Some(val.to_string()),
                    "min_length" => var.min_length = val.parse().ok(),
                    "values" => {
                        let vals: Vec<String> = val
                            .trim_matches(|c| c == '[' || c == ']')
                            .split(',')
                            .map(|s| s.trim().trim_matches('"').to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        var.values = vals;
                    }
                    _ => {}
                }
            }
        }
    }
    if let Some(var) = current {
        vars.push(var);
    }

    Schema { vars }
}

fn validate(schema: &Schema) -> Vec<String> {
    let mut errors = Vec::new();

    for var in &schema.vars {
        let value = env::var(&var.name).ok();

        let effective = match (&value, &var.default) {
            (Some(v), _) => Some(v.clone()),
            (None, Some(d)) => Some(d.clone()),
            (None, None) => None,
        };

        match &effective {
            None if var.required => {
                errors.push(format!("{}: MISSING (required)", var.name));
            }
            Some(v) => {
                if let Some(min_len) = var.min_length {
                    if v.len() < min_len {
                        errors.push(format!(
                            "{}: too short ({} < {} chars)",
                            var.name,
                            v.len(),
                            min_len
                        ));
                    }
                }
                if !var.values.is_empty() && !var.values.contains(v) {
                    errors.push(format!(
                        "{}: invalid value '{}' (expected one of: {})",
                        var.name,
                        v,
                        var.values.join(", ")
                    ));
                }
                if let Some(ref var_type) = var.var_type {
                    match var_type.as_str() {
                        "integer" => {
                            if v.parse::<i64>().is_err() {
                                errors.push(format!("{}: not a valid integer", var.name));
                            }
                        }
                        "float" => {
                            if v.parse::<f64>().is_err() {
                                errors.push(format!("{}: not a valid float", var.name));
                            }
                        }
                        "bool" => {
                            if !["true", "false", "1", "0"].contains(&v.as_str()) {
                                errors.push(format!("{}: not a valid bool", var.name));
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    errors
}

fn print_status(schema: &Schema) {
    println!();
    for var in &schema.vars {
        let value = env::var(&var.name).ok();
        let (status, detail) = match (&value, &var.default) {
            (Some(v), _) => {
                let preview = if v.len() > 20 {
                    format!("{}...", &v[..20])
                } else {
                    v.clone()
                };
                ("ok", format!("set ({})", preview))
            }
            (None, Some(d)) => ("ok", format!("default ({})", d)),
            (None, None) if var.required => ("err", "MISSING (required)".to_string()),
            (None, None) => ("ok", "not set (optional)".to_string()),
        };

        let marker = if status == "ok" { "+" } else { "x" };
        println!("  {:<20} [{}]  {}", var.name, marker, detail);
    }
    println!();
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("check");
    let schema_path = "envguard.toml";

    let schema = parse_schema(schema_path);

    match command {
        "check" => {
            print_status(&schema);
            let errors = validate(&schema);
            if errors.is_empty() {
                println!("  All variables valid.");
            } else {
                println!("  {} error(s) found:", errors.len());
                for e in &errors {
                    println!("    - {}", e);
                }
                process::exit(1);
            }
        }
        "init" => {
            for var in &schema.vars {
                let val = var.default.as_deref().unwrap_or("");
                let comment = if var.required { "# required" } else { "# optional" };
                println!("{}=\"{}\" {}", var.name, val, comment);
            }
        }
        _ => {
            eprintln!("Usage: envguard [check|init]");
            process::exit(1);
        }
    }
}
