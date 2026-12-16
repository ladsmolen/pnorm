#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Normalized {
    pub path: String,
    pub traversal: bool,
    pub absolute: bool,
}

pub fn normalize(input: &str) -> Normalized {
    let absolute = input.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    let mut traversal = false;

    for raw in input.split('/') {
        match raw {
            "" | "." => continue,
            ".." => {
                let can_pop = matches!(parts.last(), Some(last) if *last != "..");
                if can_pop {
                    parts.pop();
                } else if absolute {
                    traversal = true;
                } else {
                    traversal = true;
                    parts.push("..");
                }
            }
            part => parts.push(part),
        }
    }

    let path = if absolute {
        if parts.is_empty() {
            "/".to_string()
        } else {
            format!("/{}", parts.join("/"))
        }
    } else if parts.is_empty() {
        ".".to_string()
    } else {
        parts.join("/")
    };

    Normalized {
        path,
        traversal,
        absolute,
    }
}
