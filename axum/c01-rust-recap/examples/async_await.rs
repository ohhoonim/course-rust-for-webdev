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