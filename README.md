# 앱 사용 시간 추적기

Windows에서 실행 중인 앱별 사용 시간을 자동으로 기록하는 트레이 앱입니다.

## 주요 기능

- 현재 포그라운드(활성) 창의 앱 사용 시간을 1초 단위로 기록
- 오늘 사용 시간 및 누적 사용 시간 표시
- 시스템 트레이 상주 — X 버튼을 눌러도 백그라운드에서 계속 추적
- 추적 일시정지 / 재개
- 데이터는 `%APPDATA%\AppTracker\data.json`에 자동 저장

## 스크린샷

> 추후 추가 예정

## 다운로드 (릴리즈)

[Releases 페이지](../../releases/latest)에서 `app-tracker.exe`를 내려받아 바로 실행할 수 있습니다.
설치 과정 없이 `.exe` 파일 하나로 동작합니다.

## 직접 빌드하기

### 사전 요구사항

- [Rust](https://rustup.rs/) (stable)
- Windows 10 이상

### 빌드

```bash
cargo build --release
```

빌드된 파일: `target/release/app-tracker.exe`

## 사용 방법

1. `app-tracker.exe` 실행
2. 오른쪽 패널에서 추적할 앱 프로세스를 찾아 **+ 추적 추가** 클릭
3. 해당 앱을 사용하면 시간이 자동으로 기록됨
4. X 버튼 → 트레이로 최소화 (추적 계속)
5. 트레이 아이콘 우클릭 → **종료** 로 완전히 종료

## 데이터 저장 위치

```
%APPDATA%\AppTracker\data.json
```

## 기술 스택

- [Rust](https://www.rust-lang.org/)
- [egui / eframe](https://github.com/emilk/egui) — GUI
- [tray-icon](https://github.com/tauri-apps/tray-icon) — 시스템 트레이
- Windows API (`windows` crate) — 포그라운드 프로세스 감지

## 라이선스

MIT
