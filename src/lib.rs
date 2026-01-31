pub fn run(config: Config) -> Result<(), std::io::Error> {
    let file = std::fs::read_to_string(config.file)?;

    let result = search(&file, &config.query.to_lowercase());
    let size = result.len();
    for line in result {
        println!("{}", line);
    }
    println!("Found {} matches", size);

    Ok(())
}

fn search<'a>(content: &'a str, query: &str) -> Vec<&'a str> {
    let mut result = Vec::new();
    for line in content.lines() {
        if line.to_lowercase().contains(query) {
            result.push(line);
        }
    }

    result
}

pub struct Config<'a> {
    file: &'a String,
    query: &'a String,
}

impl<'a> Config<'a> {
    pub fn new(args: &'_ [String]) -> Result<Config<'_>, &'_ str> {
        if args.len() < 3 {
            return Err("Not enough arguments");
        }
        Ok(Config {
            file: &args[1],
            query: &args[2],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_new() {
        let args = vec!["grep".to_string(), "foo".to_string(), "bar.txt".to_string()];
        let config = Config::new(&args).unwrap();
        assert_eq!(config.file, "bar.txt");
        assert_eq!(config.query, "foo");
    }
}
