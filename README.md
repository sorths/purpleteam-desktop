# PurpleTeam Desktop

승인된 대상만 점검하도록 설계한 가벼운 Purple Team 데스크톱 앱입니다.

Tauri, React, TypeScript, Rust로 만들어졌으며, 로컬 데스크톱 환경에서 승인 범위(scope)를 등록한 뒤 병렬 TCP 포트 점검을 수행하고 결과를 JSON/Markdown 형태로 남깁니다.

> 이 프로젝트는 학습, 내부 보안 점검, 승인된 자산 검증을 위한 도구입니다. 소유하지 않았거나 명시적으로 허가받지 않은 대상에 사용하지 마세요.

## 주요 기능

- 승인 대상(scope) 등록 및 관리
- 기본 병렬 TCP 포트 점검
- 포트 범위 입력 지원
- 상태별 결과 분류
- 세션 JSON 저장
- Markdown 리포트 생성
- Python 런타임 없이 동작하는 Rust 기반 스캔 백엔드
- Tauri 기반 가벼운 데스크톱 UI

## 포트 상태 분류

| 상태 | 의미 |
| --- | --- |
| `open` | TCP 연결 성공 |
| `connection_refused` | 대상이 연결을 명시적으로 거부 |
| `closed` | 명확한 세부 원인 없이 연결 실패 |
| `filtered` | 타임아웃을 필터링 상태로 해석하도록 설정한 경우 |
| `timeout` | 제한 시간 내 응답 없음 |
| `host_unreachable` | 호스트 또는 네트워크 도달 불가 |
| `dns_failed` | DNS 해석 실패 |

## 기술 스택

- Tauri 2
- React
- TypeScript
- Vite
- Rust
- Lucide React

## 설치

### 필요 환경

- Node.js
- npm
- Rust / Cargo
- Tauri 개발 환경

Windows에서 Tauri를 처음 사용하는 경우 WebView2와 Rust 빌드 도구가 필요할 수 있습니다.

### 의존성 설치

```bash
npm install
```

## 실행

```bash
npm run tauri dev
```

앱이 실행되면 다음 순서로 사용합니다.

1. `Scope`에서 승인된 대상 추가
2. `Scan`에서 대상 선택
3. 포트 범위 입력
4. `Authorized target confirmed` 체크 확인
5. `Run scan` 클릭
6. `Results`에서 결과 확인
7. `Reports`에서 Markdown 리포트 생성

## 사용 예시

### 로컬 테스트

`Scope`에 다음 값을 등록합니다.

```text
Target: 127.0.0.1
Owner: local test
Reason: demo
```

`Scan`에서 다음 값을 입력합니다.

```text
Target: 127.0.0.1
Ports: 1-1024
Timeout: 500
Concurrency: 50
Timeout state: timeout
```

### 특정 포트만 점검

```text
Ports: 22,80,443,445,3389
```

### 범위와 단일 포트 혼합

```text
Ports: 22,80,443,8000-8100
```

## 데이터 저장 위치

개발 모드 기준으로 앱 실행 폴더 아래에 데이터가 저장됩니다.

```text
pt_desktop_data/
  pt_config/
    scope.json
  pt_sessions/
    *.json
    *.md
```

## 프로젝트 구조

```text
purpleteam-desktop/
  src/
    App.tsx
    main.tsx
    styles.css
  src-tauri/
    src/main.rs
    tauri.conf.json
    Cargo.toml
  docs/
    USER_GUIDE.md
  package.json
  README.md
```

## 빌드

프론트엔드만 빌드:

```bash
npm run build
```

Tauri 앱 빌드:

```bash
npm run tauri build
```

## 검증된 명령

개발 중 다음 명령으로 확인했습니다.

```bash
npm run build
cargo check
npm audit --omit=dev
```

## 안전 정책

이 앱은 다음 기능을 포함하지 않습니다.

- 페이로드 생성
- 리버스 리스너
- 익스플로잇 실행
- 인증 우회
- 파괴적 동작
- 승인되지 않은 대상 자동 점검

스캔 전 대상은 반드시 scope에 등록되어 있어야 하며, UI에서 승인 대상 확인 체크가 필요합니다.

## 로드맵

- CSV 리포트 내보내기
- 서비스 배너 수집
- 위험도 자동 분류
- 세션 비교 기능
- 앱 설정 화면
- 결과 필터링 및 검색

## 라이선스

아직 라이선스가 정해지지 않았습니다. 공개 저장소로 배포하려면 `LICENSE` 파일을 추가하는 것을 권장합니다.
