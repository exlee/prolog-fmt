#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AssignmentOperator {
    Is,
    Colon,
    Equals,
    HashEquals,
    Hyphen,
}

impl AssignmentOperator {
    pub(super) fn text(self) -> &'static str {
        match self {
            Self::Is => "is",
            Self::Colon => ":",
            Self::Equals => "=",
            Self::HashEquals => "#=",
            Self::Hyphen => "-",
        }
    }

    pub(super) fn is_attached(self) -> bool {
        matches!(self, Self::Colon | Self::Hyphen)
    }
}

#[derive(Debug)]
pub(super) struct AssignmentWindow {
    pub(super) operator: AssignmentOperator,
    pub(super) indentation: usize,
    pub(super) end_line: usize,
    pub(super) members: Vec<AssignmentMember>,
}

#[derive(Debug)]
pub(super) struct AssignmentMember {
    pub(super) line_index: usize,
    pub(super) assignment: Assignment,
}

#[derive(Debug)]
pub(super) struct Assignment {
    pub(super) operator: AssignmentOperator,
    pub(super) indentation: usize,
    pub(super) left: String,
    pub(super) value: String,
    pub(super) suffix: String,
    pub(super) numeric: bool,
}

pub(super) fn find_assignment(line: &str) -> Option<Assignment> {
    let operator = find_assignment_operator(line)?;
    let indentation = line
        .chars()
        .take_while(|character| character.is_whitespace())
        .count();
    let left = line[..operator.1].trim_end().to_owned();
    let remainder = line[operator.2..].trim_start();
    let trimmed_end = remainder.trim_end_matches(char::is_whitespace);
    let suffix_start = if trimmed_end.ends_with([',', '.', ';']) {
        trimmed_end.len() - 1
    } else {
        trimmed_end.len()
    };
    let value = remainder[..suffix_start].trim().to_owned();
    if left.trim().is_empty() || value.is_empty() {
        return None;
    }
    let suffix = remainder[suffix_start..].trim().to_owned();
    let numeric = value.parse::<f64>().is_ok();
    Some(Assignment {
        operator: operator.0,
        indentation,
        left,
        value,
        suffix,
        numeric,
    })
}

pub(super) fn find_assignment_operator(line: &str) -> Option<(AssignmentOperator, usize, usize)> {
    let bytes = line.as_bytes();
    let mut quote = None;
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if let Some(delimiter) = quote {
            if byte == b'\\' {
                index += usize::min(2, bytes.len() - index);
                continue;
            }
            if byte == delimiter {
                quote = None;
            }
            index += 1;
            continue;
        }
        match byte {
            b'\'' | b'"' | b'`' => quote = Some(byte),
            b'i' if line[index..].starts_with("is")
                && bytes
                    .get(index.wrapping_sub(1))
                    .is_none_or(|byte| byte.is_ascii_whitespace())
                && bytes
                    .get(index + 2)
                    .is_some_and(|byte| byte.is_ascii_whitespace()) =>
            {
                return Some((AssignmentOperator::Is, index, index + 2));
            }
            b':' if bytes.get(index + 1) != Some(&b'-') => {
                return Some((AssignmentOperator::Colon, index, index + 1));
            }
            b'#' => {
                let equals = bytes[index + 1..]
                    .iter()
                    .position(|byte| !byte.is_ascii_whitespace())
                    .map(|offset| index + 1 + offset);
                if let Some(equals) = equals
                    && bytes[equals] == b'='
                {
                    return Some((AssignmentOperator::HashEquals, index, equals + 1));
                }
            }
            b'=' if bytes
                .get(index.wrapping_sub(1))
                .is_none_or(|byte| !matches!(byte, b'<' | b'>' | b'=' | b'\\' | b':' | b'#'))
                && bytes
                    .get(index + 1)
                    .is_none_or(|byte| !matches!(byte, b'=' | b'<' | b'>' | b':')) =>
            {
                return Some((AssignmentOperator::Equals, index, index + 1));
            }
            b'-' if !matches!(bytes.get(index + 1), Some(b'-' | b'>'))
                && bytes.get(index.wrapping_sub(1)) != Some(&b':') =>
            {
                return Some((AssignmentOperator::Hyphen, index, index + 1));
            }
            _ => {}
        }
        index += 1;
    }
    None
}
