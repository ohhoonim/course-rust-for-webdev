fn main() {

}


#[derive(Debug, PartialEq)]
enum ParseError {
    Empty,
    InvalidNumber,
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_pattern_matching_handles_some_and_none() {
        let users = vec![(1, "kim@example.com"), (2, "lee@example.com")];

        let found = match find_user_email(&users, 1) {
            Some(email) => format!("found:{email}"),
            None => String::from("missing"),
        };

        let missing = match find_user_email(&users, 99) {
            Some(email) => format!("found:{email}"),
            None => String::from("missing"),
        };

        assert_eq!(found, "found:kim@example.com");
        assert_eq!(missing, "missing");
    }

    fn find_user_email(users: &[(u32, &str)], id: u32) -> Option<String> {
        users
            .iter()
            .find(|(user_id, _)| *user_id == id)
            .map(|(_, email)| (*email).to_string())
    }

    #[test]
    fn result_pattern_matching_handles_ok_and_error_variants() {
        let ok_case = match parse_positive_age(" 28 ") {
            Ok(age) => Ok(age),
            Err(err) => Err(err),
        };
        assert_eq!(ok_case, Ok(28));

        let empty_reason = match parse_positive_age("   ") {
            Ok(_) => "ok",
            Err(ParseError::Empty) => "empty",
            Err(ParseError::InvalidNumber) => "invalid",
        };
        assert_eq!(empty_reason, "empty");

        let invalid_reason = match parse_positive_age("0") {
            Ok(_) => "ok",
            Err(ParseError::Empty) => "empty",
            Err(ParseError::InvalidNumber) => "invalid",
        };
        assert_eq!(invalid_reason, "invalid");
    }

    fn parse_positive_age(input: &str) -> Result<u8, ParseError> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(ParseError::Empty);
        }

        let age: u8 = trimmed.parse().map_err(|_| ParseError::InvalidNumber)?;
        if age == 0 {
            return Err(ParseError::InvalidNumber);
        }

        Ok(age)
    }


    #[test]
    fn combined_option_and_result_pattern_matching() {
        let users = vec![(10, "park@example.com")];

        assert_eq!(
            describe_user_age(&users, 10, "34"),
            "park@example.com / 34세"
        );
        assert_eq!(
            describe_user_age(&users, 404, ""),
            "이메일 없음 / 나이 미입력"
        );
        assert_eq!(
            describe_user_age(&users, 404, "abc"),
            "이메일 없음 / 잘못된 나이 형식"
        );
    }

    fn describe_user_age(users: &[(u32, &str)], id: u32, raw_age: &str) -> String {
        // 1. Option 패턴매칭: 존재 여부 분기
        let email_label = match find_user_email(users, id) {
            Some(email) => email,
            None => "이메일 없음".to_string(),
        };

        // 2. Result 패턴매칭: 성공/실패 및 에러 원인 분기
        let age_label = match parse_positive_age(raw_age) {
            Ok(age) => format!("{age}세"),
            Err(ParseError::Empty) => String::from("나이 미입력"),
            Err(ParseError::InvalidNumber) => String::from("잘못된 나이 형식"),
        };

        format!("{email_label} / {age_label}")
    }
}
