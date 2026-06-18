# PurpleTeam Desktop 사용설명서

이 문서는 PurpleTeam Desktop을 처음 실행해서 시범 스캔까지 진행하는 방법을 설명합니다.

## 1. 앱 실행

프로젝트 폴더에서 다음 명령을 실행합니다.

```bash
npm install
npm run tauri dev
```

이미 `npm install`을 한 번 실행했다면 다음부터는 아래 명령만 사용하면 됩니다.

```bash
npm run tauri dev
```

## 2. 첫 테스트 대상 등록

가장 안전한 첫 테스트 대상은 내 컴퓨터 자신입니다.

앱의 `Scope` 영역에서 다음 값을 입력합니다.

```text
Target: 127.0.0.1
Owner: local test
Reason: demo
```

입력 후 `Add target`을 클릭합니다.

## 3. 스캔 설정

`Scan Control` 영역에서 다음 값을 입력합니다.

```text
Target: 127.0.0.1
Ports: 1-1024
Timeout: 500
Concurrency: 50
Timeout state: timeout
Authorized target confirmed: checked
```

각 항목의 의미는 다음과 같습니다.

| 항목 | 설명 |
| --- | --- |
| Target | 점검할 승인 대상 |
| Ports | 점검할 포트 목록 또는 범위 |
| Timeout | 포트 하나의 최대 대기 시간(ms) |
| Concurrency | 동시에 검사할 포트 수 |
| Timeout state | 타임아웃을 `timeout` 또는 `filtered` 중 무엇으로 기록할지 선택 |
| Authorized target confirmed | 승인 대상임을 확인하는 체크 |

## 4. 포트 입력 예시

단일 포트 여러 개:

```text
22,80,443
```

범위:

```text
1-100
```

단일 포트와 범위 혼합:

```text
22,80,443,8000-8100
```

## 5. 스캔 실행

`Run scan` 버튼을 클릭합니다.

스캔이 끝나면 `Results` 영역에 상태별 요약과 포트별 상세 결과가 표시됩니다.

## 6. 결과 해석

| 상태 | 해석 |
| --- | --- |
| Open | 포트가 열려 있고 TCP 연결이 성공했습니다. |
| Refused | 대상이 연결을 거부했습니다. 보통 서비스가 없거나 방화벽/OS가 즉시 거부한 경우입니다. |
| Closed | 연결 실패가 확인됐지만 더 구체적인 신호가 없었습니다. |
| Filtered | 타임아웃을 필터링으로 기록하도록 설정한 경우입니다. |
| Timeout | 제한 시간 안에 응답이 없었습니다. |
| Unreachable | 대상 호스트 또는 네트워크에 도달하지 못했습니다. |
| DNS failed | 도메인 이름을 IP로 해석하지 못했습니다. |

## 7. 리포트 생성

`Reports` 영역에서 저장된 세션을 선택한 뒤 `Markdown` 버튼을 클릭합니다.

리포트는 세션 JSON 파일과 같은 위치에 `.md` 파일로 생성됩니다.

## 8. 저장되는 파일

앱은 개발 모드 기준으로 다음 폴더에 데이터를 저장합니다.

```text
pt_desktop_data/
  pt_config/scope.json
  pt_sessions/*.json
  pt_sessions/*.md
```

`scope.json`에는 승인 대상 목록이 저장됩니다.

`pt_sessions/*.json`에는 스캔 결과가 저장됩니다.

## 9. 자주 겪는 상황

### Run scan 버튼이 비활성화됨

Target이 선택되어 있는지 확인하세요.

### Target is not registered 오류

먼저 `Scope`에 같은 문자열로 대상을 등록해야 합니다.

예를 들어 `127.0.0.1`로 등록했다면 스캔 대상도 `127.0.0.1`이어야 합니다.

### localhost와 127.0.0.1

두 값은 같은 컴퓨터를 가리킬 수 있지만 앱의 scope 검증에서는 다른 문자열로 취급됩니다.

`localhost`를 쓰려면 scope에도 `localhost`를 등록하세요.

### 대부분 timeout으로 나옴

대상이 응답하지 않거나, 방화벽에서 패킷을 무시하거나, timeout 값이 너무 짧을 수 있습니다.

필요하면 Timeout을 `1000` 또는 `2000`으로 늘려보세요.

## 10. 주의사항

이 앱은 반드시 소유했거나 명시적으로 허가받은 대상에만 사용해야 합니다.

공개 인터넷의 임의 대상, 타인의 서버, 허가받지 않은 회사/기관 시스템에는 사용하지 마세요.
