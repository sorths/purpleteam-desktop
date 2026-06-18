# 프로젝트 소개

## 한 줄 소개

PurpleTeam Desktop은 승인된 자산에 대해 병렬 TCP 포트 점검을 수행하고 결과를 보기 쉽게 정리하는 가벼운 데스크톱 보안 점검 도구입니다.

## 짧은 소개

PurpleTeam Desktop은 내부 보안 점검, 실습 환경, 승인된 자산 검증을 위해 만든 Tauri 기반 데스크톱 앱입니다. 사용자는 먼저 점검 대상(scope)을 등록하고, 포트 범위와 병렬 처리 수를 설정한 뒤 스캔을 실행할 수 있습니다. 결과는 상태별로 분류되어 테이블로 표시되며, 세션 JSON과 Markdown 리포트로 저장됩니다.

## 긴 소개

PurpleTeam Desktop은 CLI 기반 보안 점검 도구를 더 쉽게 사용할 수 있도록 데스크톱 UI로 확장한 프로젝트입니다. 복잡한 명령어를 직접 입력하지 않아도 승인 대상 등록, 포트 범위 설정, 병렬 스캔 실행, 결과 확인, 리포트 생성을 한 화면에서 처리할 수 있습니다.

이 프로젝트는 공격 기능을 목적으로 하지 않습니다. 페이로드 생성, 리버스 리스너, 익스플로잇 실행, 파괴적 동작은 포함하지 않았습니다. 대신 승인된 대상만 점검하도록 scope 검증과 명시적 확인 절차를 두어, 학습 환경이나 내부 보안 점검에서 안전하게 사용할 수 있는 형태를 목표로 합니다.

## GitHub 저장소 설명 예시

```text
Authorized Purple Team desktop scanner built with Tauri, React, and Rust.
```

또는 한국어로:

```text
승인된 자산 점검을 위한 Tauri 기반 Purple Team 데스크톱 포트 스캐너
```

## 핵심 키워드

```text
purple-team
tauri
rust
react
typescript
security
port-scanner
authorized-testing
desktop-app
```
