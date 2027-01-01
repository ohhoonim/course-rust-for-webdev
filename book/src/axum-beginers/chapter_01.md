# Rust 복습

## 목표

- struct: 구조체 필드를 변경하는 법 → mut
- ownership: 함수 파라미터에 &(borrow)를 사용하는 이유
- Option과 Result: 러스트에는 null이 없다.(Some<>, None), 패턴매칭(match), Result(Ok<>, Err<>)
- Async: #[tokio::main], async/await, future

---

## 상황

- struct, ownership, borrow가 기억나지 않음
- Rust에는 null 이 없는 것에 익숙하지 않음

---

## 힌트

### 의존성 추가

```bash
$ cargo add tokio --features full
```

### Rust 복습 사항(링크)

- [구조체(Structs)](../rust-beginers/chapter_09.html)
- [소유권(Ownership)](../rust-beginers/chapter_07.html)
- [Borrow와 References](../rust-beginers/chapter_08.html)
- [Option과 Result](../rust-beginers/chapter_11.html)

### Vec에 Iterator::map을 쓸 때 clone()이 필요해지는 대표적인 상황

원본 Vec을 유지한 채 각 요소를 소유권 있는 값으로 변환하거나, 클로저가 외부 참조(&T)를 캡처해 FnMut으로 여러 번 호출되면서 수명(lifetime)이 충돌할 때입니다.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Tag {
    name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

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

```

#### 참고: clone()을 피할 수 있는 대안
- 원본이 더 이상 필요 없다면: into_iter()를 사용해 소유권을 직접 가져오면 clone() 없이 변환할 수 있습니다.
- 새 구조체를 만들지 않고 빌려만 써도 되면: Vec<&Tag>나 Vec<&str>처럼 참조 벡터로 수집할 수 있습니다.

### Rust에서 Vec과 map을 쓸 때 clone() 대신 수명이나 참조를 활용해 비용을 줄이는 패턴

`Vec`과 `Iterator::map`을 쓸 때 `clone()`을 줄이는 핵심은 소유권을 새로 복제하기 전에 "정말 새 `String`/`Tag`가 필요한가?"를 먼저 묻는 것입니다. 앞선 예제에서 `clone()`이 나왔던 자리들을 수명(lifetime)과 참조로 바꾸는 대표 패턴 4가지를 정리했습니다.

#### 1. 참조를 그대로 수집하기 (`Vec<&T>`, `Vec<&str>`)
새 값으로 가공할 필요가 없거나 읽기만 할 때는 `collect::<Vec<&T>>()`로 빌린 참조 자체를 모읍니다. `prefix` 같은 외부 값도 `format!("{} {}", prefix.clone(), item)` 대신 `map` 밖에서 한 번만 포맷하거나 `&str` 슬라이스로 다루면 힙 할당과 복제를 피할 수 있습니다.

```rust
fn collect_refs<'a>(tags: &'a [Tag]) -> Vec<&'a str> {
    tags.iter().map(|tag| tag.name.as_str()).collect()
}
```

#### 2. 외부 참조와 결합할 때 `map` 안에서 `clone()` 금지
앞선 예제의 `format!("{} {}", prefix.clone(), item)`은 `prefix`가 이미 `String`이라 `format!` 매크로가 `&String`(`Display`)만으로도 동작합니다. 즉 `prefix.clone()`은 불필요한 복제였습니다.

* 문자열 조합: `format!("{prefix} {item}")`처럼 `&str`/`&String`을 그대로 전달합니다.
* 구조체 조합: 새 구조체가 내부 필드를 소유해야 하는 게 아니라면 `(&prefix, item)` 같은 참조 튜플이나 수명 파라미터 `'a`를 가진 뷰(View) 구조체(`struct TagView<'a> { prefix: &'a str, tag: &'a Tag }`)를 반환합니다.

#### 3. 원본을 안 쓸 거라면 `into_iter()`로 소유권 이전
`clone()`은 "원본을 살려둔 채 새 값을 만들 때"만 의미가 있습니다. 이후에 원본 `Vec`을 쓰지 않는다면 `into_iter()`로 요소를 그대로 꺼내 기존 힙 버퍼를 재사용하거나 이동시킵니다.

```rust
fn into_upper_names(tags: Vec<Tag>) -> Vec<String> {
    tags.into_iter()
        .map(|mut tag| {
            tag.name.make_ascii_uppercase(); // 새 String 할당 없이 제자리 수정
            tag.name
        })
        .collect()
}
```

#### 4. `Cow<'a, str>`로 "바뀐 것만 소유"하기
모든 원소를 바꾸는 게 아니라 일부 조건에서만 수정해야 한다면 `std::borrow::Cow`가 가장 알맞습니다.

* 변경이 없으면 `Cow::Borrowed(&str)`를 반환해 할당/복제 비용이 0입니다.
* 변경이 필요할 때만 `to_mut()` 또는 `into_owned()`로 `Cow::Owned(String)`을 만듭니다.

```rust
use std::borrow::Cow;

fn normalize_tags(tags: &[Tag]) -> Vec<Cow<'_, str>> {
    tags.iter()
        .map(|tag| {
            if tag.name.chars().any(|c| c.is_uppercase()) {
                Cow::Owned(tag.name.to_lowercase())
            } else {
                Cow::Borrowed(tag.name.as_str())
            }
        })
        .collect()
}
```

#### 패턴 선택 기준

| 상황 | 추천 패턴 | 비용 특성 |
| :--- | :--- | :--- |
| 원본 유지 + 읽기/필터/투영 | 참조 수집 (`&T`, `&str`) | 복사/할당 없음, 수명 `'a` 연결 |
| 원본 폐기 + 변환 | `into_iter()` + 제자리 수정 | 기존 버퍼 재사용 가능 |
| 조건부 수정 + 원본 유지 | `Cow<'a, T>` | 미변경 원소는 무복사 |
| API 경계·비동기·다중 소유 | `clone()` 또는 `Arc<T>` | `Arc`는 힙 복사 대신 참조 카운트 증가 |

#### 주의할 함정
* 수명 전염: `Vec<&'a str>`를 반환하면 호출자 스코프가 원본 `Vec`의 생존 기간에 묶입니다. 반환값이 함수 밖이나 스레드를 넘어 살아야 한다면 억지로 수명을 늘리기보다 `Cow`나 `Arc`를 고려하는 편이 낫습니다.
* 조기 최적화 경계: 작은 `Copy` 타입이나 짧은 문자열에서 과도한 제네릭 수명 파라미터를 도입하면 가독성과 컴파일 에러 메시지만 나빠질 수 있습니다.

---

### Rust에서 iter(), iter_mut(), into_iter()의 차이

Rust에서 `iter()`, `iter_mut()`, `into_iter()`의 차이는 각 요소에 어떤 소유권/빌림 형태로 접근하는지와 원본 컬렉션이 반복 후에도 살아남는지에 있습니다.

한 줄로 요약하면 다음과 같습니다.
* `iter()`: 불변 참조(`&T`)로 순회 → 원본 유지, 읽기 전용
* `iter_mut()`: 가변 참조(`&mut T`)로 순회 → 원본 유지, 제자리 수정 가능
* `into_iter()`: 값(`T`) 자체로 순회 → 원본 소비(Move), 소유권 이전/변환에 유리

#### 비교 표

| 메서드 | `Vec<T>` 기준 요소 타입 | `self` 수신 방식 | 원본 컬렉션 상태 | 주요 용도 |
| :--- | :--- | :--- | :--- | :--- |
| `iter()` | `&T` | `&self` | 유지됨 | 조회, 필터링, 참조 기반 투영 |
| `iter_mut()` | `&mut T` | `&mut self` | 유지됨 | 제자리 값 수정, 정렬/정규화 |
| `into_iter()` | `T` | `self` | 소비됨(Move) | 소유권 이전, 다른 타입으로 변환, `for x in vec` |

#### 코드 예시

```rust
fn main() {
    let mut nums = vec![10, 20, 30];

    // 1. iter(): 읽기 전용(&i32)
    let sum: i32 = nums.iter().sum();
    assert_eq!(sum, 60);

    // 2. iter_mut(): 원본을 유지한 채 제자리 수정(&mut i32)
    for n in nums.iter_mut() {
        *n += 1;
    }
    assert_eq!(nums, vec![11, 21, 31]);

    // 3. into_iter(): 소유권을 가져와 소비(i32)
    let doubled: Vec<i32> = nums.into_iter().map(|n| n * 2).collect();
    assert_eq!(doubled, vec![22, 42, 62]);

    // 이후 `nums`는 이동(move)되었으므로 다시 사용할 수 없음
}
```

#### 자주 헷갈리는 포인트

* `for x in collection`의 정체: `for` 루프는 내부적으로 `IntoIterator::into_iter`를 호출합니다. 하지만 `collection`이 `&Vec<T>`면 `&T`가 나오고, `&mut Vec<T>`면 `&mut T`가 나오며, `Vec<T>`면 `T`가 나옵니다.
* 왜 `clone()`과 연결될까? `vec.iter().map(|x| ...)`에서 `x`는 `&T`입니다. 원본 `vec`을 남기면서 소유권이 있는 `T`나 새 구조체를 만들어야 할 때 `clone()`을 쓰게 되고, 원본을 버려도 된다면 `into_iter()`로 `clone()`을 피할 수 있습니다.
* 제네릭/트레이트 경계: `IntoIterator`는 `Vec<T>`, `&Vec<T>`, `&mut Vec<T>` 모두에 구현되어 있어, 함수 시그니처에서 호출자가 세 방식 중 하나를 고르게 할 때 유용합니다.

---

### ? 연산자

Rust에서 `?` 연산자는 `Option<T>`를 반환하는 함수에서는 `None`을 조기 반환하고, `Result<T, E>`를 반환하는 함수에서는 `Err(E)`를 조기 반환(필요 시 `From` 트레이트로 에러 타입 변환)합니다. 여기에 `match` 패턴매칭을 조합하면 "중간 단계는 짧게 전파하고, 최종 경계나 특정 에러 분기만 명시적으로 처리"하는 구조를 만들 수 있습니다.

```rust
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
enum ProfileError {
    UserNotFound,
    MissingAge,
    InvalidAgeFormat,
    NegativeOrZeroAge,
}

impl From<std::num::ParseIntError> for ProfileError {
    fn from(_: std::num::ParseIntError) -> Self {
        ProfileError::InvalidAgeFormat
    }
}

/// Option을 반환하는 함수 내부에서 ? 로 None을 조기 전파
fn lookup_raw_age(users: &HashMap<&str, &str>, name: &str) -> Option<i32> {
    let raw = users.get(name)?; // 없으면 즉시 None 반환
    raw.trim().parse::<i32>().ok() // 파싱 실패 시에도 None 반환
}

/// Result를 반환하는 함수 내부에서 ? 로 Option(ok_or)과 ParseIntError(From)를 함께 전파
fn parse_verified_age(users: &HashMap<&str, &str>, name: &str) -> Result<u8, ProfileError> {
    let raw = users.get(name).ok_or(ProfileError::UserNotFound)?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ProfileError::MissingAge);
    }

    // ParseIntError -> ProfileError 자동 변환 후 조기 반환
    let parsed: i32 = trimmed.parse()?;
    if parsed <= 0 {
        return Err(ProfileError::NegativeOrZeroAge);
    }

    u8::try_from(parsed).map_err(|_| ProfileError::InvalidAgeFormat)
}

/// ? 로 전파된 결과를 최종 경계에서 match 패턴매칭으로 사용자 메시지 조합
fn format_member_summary(users: &HashMap<&str, &str>, name: &str) -> String {
    let option_hint = match lookup_raw_age(users, name) {
        Some(n) if n > 0 => format!("raw_ok={n}"),
        Some(_) => String::from("raw_non_positive"),
        None => String::from("raw_none"),
    };

    match parse_verified_age(users, name) {
        Ok(age) => format!("{name}: {age}세 ({option_hint})"),
        Err(ProfileError::UserNotFound) => format!("{name}: 사용자 없음 ({option_hint})"),
        Err(ProfileError::MissingAge) => format!("{name}: 나이 미입력 ({option_hint})"),
        Err(ProfileError::InvalidAgeFormat) => format!("{name}: 형식 오류 ({option_hint})"),
        Err(ProfileError::NegativeOrZeroAge) => format!("{name}: 범위 오류 ({option_hint})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_users() -> HashMap<&'static str, &'static str> {
        HashMap::from([
            ("kim", " 29 "),
            ("lee", ""),
            ("park", "abc"),
            ("choi", "-3"),
            ("jung", "300"),
        ])
    }

    #[test]
    fn question_mark_propagates_none_in_option_context() {
        let users = sample_users();

        assert_eq!(lookup_raw_age(&users, "kim"), Some(29));
        assert_eq!(lookup_raw_age(&users, "park"), None);
        assert_eq!(lookup_raw_age(&users, "ghost"), None);
    }

    #[test]
    fn question_mark_propagates_converted_errors_in_result_context() {
        let users = sample_users();

        assert_eq!(parse_verified_age(&users, "kim"), Ok(29));
        assert_eq!(
            parse_verified_age(&users, "ghost"),
            Err(ProfileError::UserNotFound)
        );
        assert_eq!(
            parse_verified_age(&users, "lee"),
            Err(ProfileError::MissingAge)
        );
        assert_eq!(
            parse_verified_age(&users, "park"),
            Err(ProfileError::InvalidAgeFormat)
        );
        assert_eq!(
            parse_verified_age(&users, "choi"),
            Err(ProfileError::NegativeOrZeroAge)
        );
        assert_eq!(
            parse_verified_age(&users, "jung"),
            Err(ProfileError::InvalidAgeFormat)
        );
    }

    #[test]
    fn combines_question_mark_propagation_with_pattern_matching() {
        let users = sample_users();

        assert_eq!(
            format_member_summary(&users, "kim"),
            "kim: 29세 (raw_ok=29)"
        );
        assert_eq!(
            format_member_summary(&users, "lee"),
            "lee: 나이 미입력 (raw_none)"
        );
        assert_eq!(
            format_member_summary(&users, "choi"),
            "choi: 범위 오류 (raw_non_positive)"
        );
        assert_eq!(
            format_member_summary(&users, "ghost"),
            "ghost: 사용자 없음 (raw_none)"
        );
    }
}
```

### 조합 시 핵심 포인트

| 요소 | 역할 | 주의할 점 |
| :--- | :--- | :--- |
| `Option` + `?` | `None`을 상위 호출자로 즉시 넘김 | 반환 타입이 `Option`인 함수 안에서만 사용 가능 |
| `ok_or` / `ok_or_else` | `Option`을 `Result`로 승격해 `Result` 함수의 `?`에 연결 | 에러 생성 비용이 크면 `ok_or_else` 사용 |
| `From<E>` 구현 | 외부 에러(`ParseIntError`)를 도메인 에러(`ProfileError`)로 자동 변환 | 같은 원시 에러가 여러 의미일 때는 `map_err`로 문맥 보존 |
| 가드 패턴 (`if n > 0`) | `match` 안에서 값 범위까지 한 번에 분기 | `Option`의 `None`과 파싱 실패가 같은 `raw_none`으로 뭉개질 수 있으므로 구분 필요 |




---
### async/await, Future trait 

#### ① `async` / `await` 문법

- `async fn` (또는 `async` 블록): 호출 즉시 실행되지 않고, 연산의 결과를 나타내는 `Future` 객체를 반환합니다.
- `.await`: `Future`가 완료될 때까지 현재 태스크(Task)의 실행을 일시 중단(Suspend)하고, 스레드를 차단(Block)하지 않은 채 다른 작업에 실행 권한을 양보합니다.

#### ② `Future` 트레이트

Rust 비동기의 핵심 추상화로, 내부적으로 `poll` 메서드를 가집니다.

- `Poll::Pending`: 아직 작업이 끝나지 않았음을 의미합니다. 런타임은 나중에 다시 깨울(Wake) 수 있도록 `Waker`를 등록하고 다른 작업을 처리합니다.
- `Poll::Ready(T)`: 작업이 완료되어 결과값 `T`를 반환했음을 의미합니다.

#### ③ 비동기 런타임 (Async Runtime)

Rust 표준 라이브러리에는 `Future`를 실제로 스케줄링하고 실행(Polling)하는 엔진이 없습니다. 따라서 외부 크레이트(Crate)를 선택해 사용해야 합니다.

- Tokio: 생태계 표준으로 가장 널리 쓰이는 범용 런타임 (네트워크, 웹 서버 등)
- async-std: 표준 라이브러리와 유사한 API를 제공하는 런타임
- Smol: 가볍고 단순한 구조의 런타임

#### 기본 사용 예제 (Tokio)

`Cargo.toml`에 `tokio`를 추가한 후 다음과 같이 작성합니다.

```rust
use tokio::time::{sleep, Duration};

// async fn은 Future를 반환합니다.
async fn fetch_data(id: u32) -> String {
    println!("데이터 {} 요청 중...", id);
    sleep(Duration::from_secs(1)).await; // 스레드를 블로킹하지 않고 1초 대기
    format!("데이터 {} 완료", id)
}

// #[tokio::main] 매크로가 비동기 런타임을 초기화하고 main을 실행합니다.
#[tokio::main]
async fn main() {
    // 1. 순차 실행 (.await를 바로 호출)
    let res1 = fetch_data(1).await;
    println!("{}", res1);

    // 2. 동시(Concurrent) 실행 (tokio::join! 매크로 활용)
    let (res2, res3) = tokio::join!(
        fetch_data(2),
        fetch_data(3)
    );
    println!("{}, {}", res2, res3);
}

```

### [참고] 가상스레드를 사용한 Blocking I/O방식의 비동기 처리(JAVA)

[스레드와 가상스레드](https://ohhoonim.github.io/book-springboot4-starting-with-java25/Part1-Java/02%20파일%20입출력과%20스레드/02.02%20스레드와%20가상스레드.html)



---

## 과제

N/A

## 과제 풀이

N/A
