use std::env;
use std::process;

fn greeting(args: &[String]) -> Result<String, String> {
    match args.first().map(String::as_str) {
        Some("hello") => {
            let name = args.get(1).map_or("World", String::as_str);
            Ok(format!("Hello, {name}!"))
        }
        Some("greet") => {
            let name = args
                .get(1)
                .ok_or_else(|| "Missing name. Usage: rust-cli greet <NAME>".to_string())?;
            Ok(format!("Greetings, {name}!"))
        }
        Some("--name") => {
            let name = args
                .get(1)
                .ok_or_else(|| "Missing name. Usage: rust-cli --name <NAME>".to_string())?;
            Ok(format!("Hello, {name}!"))
        }
        None => Ok("Hello, World!".to_string()),
        Some(command) => Err(format!(
            "Unknown command: {command}. Usage: rust-cli [hello|greet|--name] [NAME]"
        )),
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    match greeting(&args) {
        Ok(message) => println!("{message}"),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::greeting;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    #[test]
    fn greets_world_by_default() {
        assert_eq!(greeting(&[]), Ok("Hello, World!".to_string()));
    }

    #[test]
    fn greets_named_person() {
        assert_eq!(
            greeting(&args(&["hello", "Ada"])),
            Ok("Hello, Ada!".to_string())
        );
    }

    #[test]
    fn greet_command_requires_name() {
        assert!(greeting(&args(&["greet"])).is_err());
    }

    #[test]
    fn rejects_unknown_command() {
        assert!(greeting(&args(&["unknown"])).is_err());
    }
}
