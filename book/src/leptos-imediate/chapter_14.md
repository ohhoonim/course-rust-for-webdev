# Depoloying CSR Apps(github page)

## 1. 사전 준비

- **GitHub 저장소 생성:** Leptos CSR 프로젝트를 올릴 Git 저장소를 준비합니다.
- **WASM 타겟 추가:** 빌드에 필요한 러스트 웹어셈블리 타겟이 설치되어 있어야 합니다.
    
    ```bash
    rustup target add wasm32-unknown-unknown
    ```
    
- **Trunk 빌드 도구 설치:** 웹 애플리케이션을 빌드하기 위한 Trunk 도구가 필요합니다. (GitHub Actions 워크플로 내에서 자동으로 다운로드되도록 설정할 수 있습니다.)

## 2. GitHub Pages 배포 설정

1. GitHub 저장소의 **Settings(설정)** > **Pages** 메뉴로 이동합니다.
2. **Build and deployment** 섹션의 **Source**를 **GitHub Actions**로 변경합니다.

## 3. GitHub Actions 워크플로 설정 (배포 자동화)

프로젝트 루트에 `.github/workflows/gh-pages-deploy.yml` 파일을 만들고 아래 코드를 붙여넣습니다. 이 스크립트는 코드가 `main` 브랜치에 푸시될 때 자동으로 Rust 환경을 세팅하고, Trunk로 빌드한 뒤 GitHub Pages에 배포해 줍니다.

```
name: Release to Github Pages

on:
  push:
    branches: [main]
  workflow_dispatch:

permissions:
  contents: write
  pages: write
  id-token: write

concurrency:
  group: "pages"
  cancel-in-progress: false

jobs:
  Github-Pages-Release:
    timeout-minutes: 10
    environment:
      name: github-pages
      url: ${{ steps.deployment.outputs.page_url }}
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install nightly Rust
        uses: dtolnay/rust-toolchain@nightly
        with:
          components: clippy, rustfmt

      - name: Add WASM target
        run: rustup target add wasm32-unknown-unknown

      - name: lint
        run: cargo clippy & cargo fmt

      - name: Download and install Trunk binary
        run: wget -qO- https://github.com/trunk-rs/trunk/releases/download/v0.18.4/trunk-x86_64-unknown-linux-gnu.tar.gz | tar -xzf-

      # 중요: --public-url 옵션을 통해 리포지토리 이름을 경로에 반영하여 404 오류를 방지합니다.
      - name: Build with Trunk
        run: ./trunk build --release --public-url "${GITHUB_REPOSITORY#*/}"

      - name: Setup Pages
        uses: actions/configure-pages@v5

      - name: Upload artifact
        uses: actions/upload-pages-artifact@v3
        with:
          path: './dist'

      - name: Deploy to GitHub Pages 🚀
        id: deployment
        uses: actions/deploy-pages@v4
```

## 주의사항 (`-public-url`)

GitHub Pages는 기본적으로 `사용자이름.github.io/저장소이름/` 형태의 서브 경로(Sub-path)로 사이트를 호스팅합니다.
따라서 Trunk로 빌드할 때 `--public-url "${GITHUB_REPOSITORY#*/}"` 인자를 주어 자산 파일(CSS, JS, 파비콘 등)의 경로가 절대 경로가 아닌 리포지토리 이름을 포함한 상대 경로로 올바르게 생성되도록 처리해야 404 에러를 방지할 수 있습니다.

자세한 예제와 설정은 Leptos 문서(CSR 앱 배포) 및 관련 GitHub 예제 저장소에서 확인하실 수 있습니다.