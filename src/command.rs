#[derive(Debug, PartialEq)]
pub enum Command {
    Put { collection: String, json: String },
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    Empty,
    UnknownCommand(String),
    MissingArgument(String),
}

pub fn parse(input: &str) -> Result<Command, ParseError> {
    let mut args: Vec<&str> = Vec::new();
    let mut rest = input.trim();

    for _ in 0..2 {
        if let Some((word, after)) = rest.split_once(char::is_whitespace) {
            args.push(word);
            rest = after.trim_start();
        }
    }
    args.push(rest);

    match args.as_slice() {
        [] | [""] => Err(ParseError::Empty),
        ["put"] => Err(ParseError::MissingArgument("collection".to_string())),
        ["put", _] => Err(ParseError::MissingArgument("json".to_string())),
        ["put", collection, json] => Ok(Command::Put {
            collection: collection.to_string(),
            json: json.to_string(),
        }),
        [command, ..] => Err(ParseError::UnknownCommand(command.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(collection: &str, json: &str) -> Result<Command, ParseError> {
        Ok(Command::Put {
            collection: collection.to_string(),
            json: json.to_string(),
        })
    }

    #[test]
    fn parses_put() {
        assert_eq!(
            parse("put movies {\"title\": \"Alien\"}\n"),
            put("movies", r#"{"title": "Alien"}"#)
        );
        assert_eq!(parse("put books {}"), put("books", "{}"));
    }

    #[test]
    fn keeps_spaces_inside_json() {
        let json = r#"{ "title": "Spider  Man", "year": 2002 }"#;
        assert_eq!(parse(&format!("put movies {json}")), put("movies", json));
    }

    #[test]
    fn blank_line_is_empty() {
        assert_eq!(parse(""), Err(ParseError::Empty));
        assert_eq!(parse("  \t \n"), Err(ParseError::Empty));
    }

    #[test]
    fn rejects_unknown_command() {
        for (line, name) in [("get", "get"), ("get movies", "get"), ("fetch movies 1", "fetch")] {
            assert_eq!(parse(line), Err(ParseError::UnknownCommand(name.to_string())));
        }
    }

    #[test]
    fn reports_missing_arguments() {
        assert_eq!(
            parse("put"),
            Err(ParseError::MissingArgument("collection".to_string()))
        );
        assert_eq!(
            parse("put movies"),
            Err(ParseError::MissingArgument("json".to_string()))
        );
    }

    #[test]
    fn ignores_extra_spaces_between_words() {
        assert_eq!(parse("  put    movies   {}  "), put("movies", "{}"));
        assert_eq!(parse("put\tmovies\t{}"), put("movies", "{}"));
        assert_eq!(
            parse("put    movies"),
            Err(ParseError::MissingArgument("json".to_string()))
        );
    }
}
