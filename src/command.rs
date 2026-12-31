#[derive(Debug, PartialEq)]
pub enum Command {
    Put { collection: String, json: String },
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    Empty,
    UnknownCommand(String),
    MissingArgument(String),
    ExtraSpace,
}

pub fn parse(input: &str) -> Result<Command, ParseError> {
    // At most three parts, so spaces inside the JSON are left alone.
    let args: Vec<&str> = input.trim().splitn(3, char::is_whitespace).collect();

    match args.as_slice() {
        [] | [""] => Err(ParseError::Empty),
        ["put"] => Err(ParseError::MissingArgument("collection".to_string())),
        // Two spaces after `put` leave an empty string between them.
        ["put", "", ..] => Err(ParseError::ExtraSpace),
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
    fn extra_spaces_never_give_an_empty_collection() {
        assert_eq!(parse("put  movies {}"), Err(ParseError::ExtraSpace));
        assert_eq!(parse("put  movies"), Err(ParseError::ExtraSpace));
        // The spare space goes to the JSON, where it is harmless.
        assert_eq!(parse("  put movies  {}  "), put("movies", " {}"));
    }
}
