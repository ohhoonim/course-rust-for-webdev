fn main() {
}

// ownership

#[derive(Debug, PartialEq)]
struct Note {
    body: String,
}

#[derive(Debug, Clone, PartialEq)]
struct CloneableNote {
    body: String,
}

#[derive(Debug, Clone, PartialEq)]
struct Tag {
    name: String,
}


#[cfg(test)]
mod tests {
    use super::*;

    // =========================================================
    // 소유권 이전(Move)이 발생하는 상황
    // =========================================================

    /// 1. 변수 바인딩: 힙 메모리를 소유한 값(Copy가 아닌 타입)을 다른 변수로 대입하면 소유권이 이동한다.
    #[test]
    fn move_on_variable_binding() {
        let original = Note {
            body: String::from("hello"),
        };

        // original -> moved 로 소유권 이전
        let moved = original;
        assert_eq!(moved.body, "hello");

        // 아래 줄은 컴파일 에러(E0382: borrow of moved value: `original`):
        // assert_eq!(original.body, "hello");
    }

    /// 2. 함수의 파라미터, 응답 전달: 값으로 넘기면 이동하고, 반환값으로 돌려받아야 다시 쓸 수 있다.
    #[test]
    fn move_on_function_args_and_return() {
        let note = Note {
            body: String::from("rust"),
        };

        // 파라미터로 전달되면서 소유권이 consume_note로 이동
        let len = consume_note(note);
        assert_eq!(len, 4);
        // 이후 `note`는 사용 불가

        // 소유권을 다시 돌려받으면(반환 전달) 호출자가 계속 사용 가능
        let returned = pass_through_note(Note {
            body: String::from("ownership"),
        });
        assert_eq!(returned.body, "ownership");
    }

    fn consume_note(note: Note) -> usize {
        note.body.len()
    }

    fn pass_through_note(note: Note) -> Note {
        note
    }

    // =========================================================
    // Borrow와 FnMut
    // =========================================================

    /// 1. 함수 파라미터에 &를 사용하는 이유:
    ///    소유권을 넘기지 않고 읽기(&T) 또는 수정(&mut T)만 하기 위함이다.
    #[test]
    fn why_use_reference_in_params() {
        let mut note = Note {
            body: String::from("draft"),
        };

        // &mut로 빌려 수정
        append_borrowed(&mut note, " v1");
        // &로 빌려 읽기 (소유권은 여전히 note에 있음)
        let len = measure_borrowed(&note);

        assert_eq!(len, 8);
        assert_eq!(note.body, "draft v1");
    }

    fn measure_borrowed(note: &Note) -> usize {
        note.body.len()
    }

    fn append_borrowed(note: &mut Note, suffix: &str) {
        note.body.push_str(suffix);
    }

    /// 2. FnMut과 빌림의 관계:
    ///    클로저 내부에서 외부 상태를 변경(&mut)하면 해당 클로저는 FnMut이 된다.
    #[test]
    fn borrow_and_fn_mut() {
        let mut count = 0;

        // `count`를 가변 참조(&mut)로 캡처하므로 클로저가 FnMut으로 추론됨
        let mut increment = || {
            count += 1;
        };

        apply_mut_closure(&mut increment);

        // 클로저가 끝난 뒤 원래 변수로 다시 읽을 수 있음
        assert_eq!(count, 2);
    }

    fn apply_mut_closure<F>(mut f: F)
    where
        F: FnMut(),
    {
        f();
        f();
    }

    /// 3. derive(Clone)이 필요한 이유:
    ///    Move 이후에도 원본을 유지하거나, 여러 곳에 독립적인 사본이 필요할 때
    ///    명시적으로 깊은 복사(clone)를 하기 위함이다.
    #[test]
    fn why_derive_clone_is_needed() {
        let source = CloneableNote {
            body: String::from("template"),
        };

        // clone()으로 독립적인 사본 생성
        let copy = source.clone();

        // source와 copy 모두 유효하며 서로 독립적
        assert_eq!(source, copy);
        assert_eq!(source.body, "template");
        assert_eq!(copy.body, "template");
    }

    /// 1. 원본 Vec을 소비하지 않고(iter()) 각 요소를 소유권 있는 새 Vec으로 변환할 때
    #[test]
    fn map_requires_clone_to_keep_original_vec() {
        let tags = vec![
            Tag {
                name: String::from("rust"),
            },
            Tag {
                name: String::from("ownership"),
            },
        ];

        // iter()는 &Tag를 yields하므로, 소유권이 있는 Tag를 만들려면 clone()이 필요하다.
        let upper_tags: Vec<Tag> = tags
            .iter()
            .map(|tag| {
                let mut cloned = tag.clone();
                cloned.name = cloned.name.to_uppercase();
                cloned
            })
            .collect();

        // 원본 `tags`는 이동(move)되지 않았으므로 그대로 검증 가능
        assert_eq!(tags[0].name, "rust");
        assert_eq!(upper_tags[0].name, "RUST");
        assert_eq!(upper_tags[1].name, "OWNERSHIP");
    }

    /// 2. map 클로저가 외부 참조(&String)를 복제해 새 Vec의 원소로 조합할 때
    #[test]
    fn map_requires_clone_when_combining_borrowed_prefix() {
        let prefix = String::from("[dev]");
        let items = vec![String::from("api"), String::from("auth")];

        // `prefix`를 move하면 map 클로저가 FnOnce가 되어 두 번째 요소 처리에서 실패한다.
        // `&prefix`를 빌려와 `clone()`으로 소유 문자열을 만들어야 한다.
        let formatted: Vec<String> = items
            .iter()
            .map(|item| format!("{} {}", prefix.clone(), item))
            .collect();

        assert_eq!(prefix, "[dev]");
        assert_eq!(formatted, vec!["[dev] api", "[dev] auth"]);
    }






}
