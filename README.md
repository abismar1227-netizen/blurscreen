# Blur Screen — 화면공유용 블러 창

> **BlurScreen** shows a heavily blurred live copy of your screen in its own window.
> Share only that window in Discord (or any screen-sharing app) and viewers see the blur,
> never your real screen. Runs on Windows 10 1903+ and macOS 12.3+. Free and open source (MIT).
>
> **Download:** [GitHub Releases](https://github.com/abismar1227-netizen/blurscreen/releases)
> · **[Code signing policy](CODE_SIGNING.md)** · **License:** [MIT](LICENSE)

현재 화면을 강하게 블러 처리한 모습을 창 하나로 보여주는 프로그램입니다.
디스코드 화면공유에서 **이 창만** 공유하면, 상대에게는 블러된 화면만 보이고
실제 화면(원고)은 절대 전송되지 않습니다.

- 캡처는 OS 공식 API(macOS: ScreenCaptureKit / Windows: Graphics Capture)가 수행
- 기본 10fps + 강한 축소 + 변경 감지라 CPU를 거의 쓰지 않음 → 디스코드 연결에 부담 없음
- 블러는 "해상도 축소(비가역)" 기반이라 어떤 방법으로도 글자를 복원할 수 없음
- 메뉴 막대(macOS)·알림 영역(Windows) 아이콘과 공유 창 우클릭으로 모든 설정 조작
- **즉시 가림**: 전역 단축키 한 번이면 캡처를 멈추고 보호 화면으로 전환
- 화면 변화가 없어도 2초마다 화면을 다시 내보내 공유 쪽 연결을 유지
- 동작 기록(로그)으로 공유가 끊긴 시각의 앱 상태를 확인 가능 (화면 내용은 기록하지 않음)

## 내려받기

[Releases](https://github.com/abismar1227-netizen/blurscreen/releases) 페이지에서
`BlurScreen-windows.zip` 또는 `BlurScreen-mac.zip`을 받으세요.

### Code signing policy

Windows용 `BlurScreen.exe`는 SignPath Foundation 오픈소스 프로그램을 통해 서명할 예정입니다
(심사 통과 전까지는 서명되지 않은 상태로 배포).
Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).
자세한 내용과 개인정보 처리 방침은 [CODE_SIGNING.md](CODE_SIGNING.md)를 보세요.

## 정식 배포판 만들기 (Releases, 자동)

**방법 1 — GitHub 웹에서 버튼으로:** 저장소 **Actions** 탭 → 왼쪽 **release** →
오른쪽 **Run workflow** → 브랜치 `main` 그대로 → 초록색 **Run workflow**.
`Cargo.toml`의 `version`으로 `v0.6.0` 같은 태그가 자동으로 만들어지고,
macOS/Windows 배포판이 Releases 페이지에 올라갑니다.

**방법 2 — 태그 푸시:** 태그 이름은 `Cargo.toml`의 `version`과 같아야 합니다 (다르면 빌드가 멈춥니다).

```bash
git tag v0.6.0
git push origin v0.6.0
```

같은 버전으로 두 번 배포할 수는 없으니, 새로 배포할 때는 먼저 `Cargo.toml`의 `version`을 올리세요.

SignPath 설정(저장소 변수 `SIGNPATH_ORGANIZATION_ID` 등)이 들어가 있으면 Windows exe는
서명 요청을 거쳐 서명된 상태로 올라갑니다. 서명 요청은 SignPath 웹에서 직접 승인해야 진행됩니다.

## 테스트 빌드 (GitHub Actions — 자동)

이 저장소에 `.github/workflows/build.yml` 이 있으면, 커밋할 때마다 클라우드에서
macOS/Windows 배포판이 자동으로 빌드됩니다.

1. 저장소 상단 **Actions** 탭 → 왼쪽 **build** → 초록색으로 끝난 실행을 클릭
2. 페이지 하단 **Artifacts**에서 `BlurScreen-mac`, `BlurScreen-windows` 다운로드
3. 받은 파일의 압축을 한 번 풀면 안에 지인에게 보낼 zip이 들어 있습니다
   - `BlurScreen-mac.zip` — BlurScreen.app + 안내문 (Apple Silicon/Intel 겸용)
   - `BlurScreen-windows.zip` — BlurScreen.exe + 안내문
4. 그 zip을 그대로 지인에게 전달하면 됩니다 (안내문에 첫 실행 방법이 적혀 있음)

수동으로 다시 빌드하려면 Actions 탭 → build → **Run workflow** 버튼.
Artifacts는 90일 뒤 지워지므로 받은 zip은 따로 보관해 두세요.

## 내 맥에서 직접 빌드 (선택)

```bash
cargo build --release          # 실행 파일: target/release/blurscreen
./target/release/blurscreen    # 바로 실행

bash packaging/make_app.sh     # 배포용 BlurScreen.app 생성 (dist/ 폴더)
```

직접 빌드한 .app은 현재 맥과 같은 종류(Apple Silicon)에서만 돕니다.
인텔 맥 지인까지 커버하려면 Actions 빌드를 쓰세요.

## 사용법

1. 프로그램 실행 (첫 실행 시 화면 기록 권한 허용 → 앱 재시작)
2. 디스코드 → 화면 공유 → 창 탭 → **Blur Screen** 선택
3. 평소처럼 작업 — 상대에게는 블러 화면만 보입니다

공유 중에는 창을 **최소화하지 말고 다른 창 뒤에 가려두세요**
(최소화하면 공유 화면이 멈출 수 있습니다).

### 메뉴

메뉴 막대(macOS) 또는 작업 표시줄 알림 영역(Windows)의 모니터 모양 아이콘을
클릭하거나, 공유 창을 우클릭하면 같은 메뉴가 열립니다.

| 메뉴 | 기능 |
|---|---|
| 상태 줄 | 지금 상태 (실시간/동결/가림, 블러 강도, fps, 모니터) |
| 즉시 가림 / 가림 해제 | 캡처를 멈추고 보호 화면으로 전환 / 다시 시작 |
| 화면 동결 | 마지막 블러 화면에서 멈춤 |
| 블러 강도 · 프레임 속도 · 모니터 | 각각 선택 |
| 공유 화면에 상태 배지 표시 | 왼쪽 아래에 "블러 중"/"동결" 표시 (기본 꺼짐) |
| 화면 기록 권한 설정 열기 | macOS 전용 |
| 동작 기록 폴더 열기 | 로그 파일 위치 열기 |
| 종료 | 앱 종료 (창의 X 버튼도 종료) |

아이콘 모양: 글줄 = 실시간, 일시정지 = 동결, 꽉 찬 화면 = 가림

### 단축키

| 키 | 기능 |
|---|---|
| **⌃⌥⌘B** (macOS) / **Ctrl+Alt+Shift+B** (Windows) | 즉시 가림 켜기/끄기 — 다른 앱 사용 중에도 동작 |
| `1` / `2` / `3` | 블러 강도 약 / 중 / 강 (기본: 중) |
| `F` | 프레임레이트 5 → 10 → 15fps (기본: 10) |
| `M` | 모니터 전환 |
| `Space` | 화면 동결 / 해제 |

`1`~`Space`는 공유 창을 클릭한 상태에서 동작합니다.
설정은 `~/.blurscreen.conf`에 저장됩니다. 강도 변경은 화면에 다음
변화가 생기는 순간(마우스만 움직여도) 적용됩니다.

### 동작 기록 (로그)

| OS | 위치 |
|---|---|
| macOS | `~/Library/Logs/BlurScreen/blurscreen.log` |
| Windows | `%LOCALAPPDATA%\BlurScreen\logs\blurscreen.log` |

캡처 시작·재구성 사유, 오류, 잠자기 복귀, 공유 창 가려짐, 10분마다의 처리량 등을
시각과 함께 남깁니다. 1MB를 넘으면 `blurscreen.old.log`로 넘기고 새로 씁니다.
디스코드 공유가 끊긴 시각과 맞춰 보면 원인을 좁히는 데 도움이 됩니다.

## 개발 메모

- 보호 화면의 한글 문구는 `tools/gen_text_assets.py`로 미리 그려 둔 마스크입니다
  (Noto Sans CJK KR, SIL Open Font License). 문구를 바꾸면 스크립트를 다시 실행하세요.
- 앱 아이콘은 `tools/gen_app_icon.py`로 생성합니다 (macOS `.icns`, Windows `.ico`, 창 아이콘).
  Windows 실행 파일에는 `build.rs`가 빌드할 때 아이콘을 넣습니다.
- `src/blur.rs`, `src/cover.rs`, `src/icons.rs`, `src/log.rs`는 플랫폼과 무관한 순수 코드라
  어느 OS에서든 단위 테스트할 수 있습니다.

## 문제 해결

| 증상 | 해결 |
|---|---|
| 창 제목에 "화면 기록 권한이 필요합니다" | 시스템 설정 → 개인정보 보호 및 보안 → 화면 기록 허용 후 앱 재시작 |
| "화면을 연결하고 있습니다"에서 멈춤 | 마우스를 움직여 보세요 (화면 변화가 없으면 첫 프레임이 늦게 옵니다) |
| 단축키가 안 먹힘 | 다른 앱이 같은 조합을 쓰는 중일 수 있음 — 메뉴의 즉시 가림을 사용하세요 |
| 캡처 오류 표시 | 자동 재연결됩니다. 해상도 변경·잠자기 복귀 직후 잠깐 나타날 수 있음 |

## 요구 환경

- macOS 12.3 이상 / Windows 10 버전 1903 이상
- 직접 빌드 시: Rust 툴체인(`cargo`)

## 라이선스

[MIT License](LICENSE). 보호 화면의 한글 문구 마스크는 Noto Sans CJK KR(SIL Open Font License 1.1)로 그렸습니다.
