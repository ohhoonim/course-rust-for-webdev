use std::{cell::RefCell};

fn main() {}

#[derive(Debug, Clone)]
struct Todo {
    id: i64,
    title: String,
    is_done: bool,
}

#[derive(Debug, Clone)]
struct TodoB {
    id: i64,
    title: String,
    is_done: RefCell<bool>,
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_update_struct_field() {
        let new_job = Todo {
            id: 1,
            title: "go to office".to_string(),
            is_done: false,
        };

        // 컴파일 에러
        // new_job.is_done = true;
    }

    // RefCell은 "단일 스레드에서, 짧게, 동기적으로" 값을 바꿀 때만 적절합니다. 
    // 비동기 태스크 간에 공유하는 상태로는 부적절하며, 
    // axum 핸들러의 공유 상태로는 쓸 수 없습니다.
    #[test]
    fn test_update_non_mut_borrow_struct_field() {
        let new_job = TodoB {
            id: 1,
            title: "go to office".to_string(),
            is_done: RefCell::new(false),
        };

        new_job.is_done.replace(true);

        assert_eq!(new_job.is_done.take(), true);
    }

    // 값을 소유한 바인딩을 mut로 선언해 컴파일 타임에 배타적 쓰기 권한을 얻고, 
    // 구조체 필드를 직접 대입한다
    // 그 바인딩으로부터 &mut를 새로 만들려면 mut 선언이 필요합니다.
    // axum에서 특정 필드에 대한 상태공유가 필요하다면 Arc<Mutex<_>> 를 사용하면된다.
    #[test]
    fn test_update_mut_struct_field() {
        let mut new_job = Todo {
            id: 1,
            title: "go to office".to_string(),
            is_done: false,
        };

        new_job.is_done = true;
        assert_eq!(new_job.is_done, true);
    }
}
