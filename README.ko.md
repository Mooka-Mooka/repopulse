# RepoPulse

**그 오픈소스 프로젝트, 아직 살아 있나요 — 아니면 조용히 죽어 가고 있나요?**

[English](README.md) | [العربية](README.ar.md) | [简体中文](README.zh-CN.md) | [한국어](README.ko.md)

[![Rust](https://img.shields.io/badge/Rust-stable-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Axum](https://img.shields.io/badge/Axum-0.8-blue)](https://github.com/tokio-rs/axum)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-4-38bdf8?logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

RepoPulse는 공개 GitHub 저장소의 "맥박"을 측정하는 **Rust**로 작성된
완전한 웹 애플리케이션입니다. 저장소 URL(또는 `owner/repo`만)을 붙여
넣으면 GitHub REST API에서 실시간 데이터를 가져와 **0~100점의 맥박
점수**, 한 줄 결론, 여섯 가지 가중 세부 점수, 그리고 실제 데이터에서
도출한 강점과 위험 목록으로 바꿔 줍니다. 결과는 MOOKA 브랜드 카드로
표시되며 복사하거나 X에 공유할 수 있습니다.

웹 인터페이스 자체가 **네 가지 언어**(영어, 아랍어, 중국어 간체,
한국어)로 완전히 제공되며 헤더에 언어 전환기가 있습니다. 아랍어는
오른쪽에서 왼쪽(RTL), 나머지 셋은 왼쪽에서 오른쪽(LTR)으로 표시됩니다.
선택한 언어는 쿠키에 저장되어 링크와 폼을 통해 유지되며, 첫 방문 시
브라우저의 `Accept-Language`에서 감지하고, 없으면 아랍어로 대체됩니다.
이 문서도 같은 네 언어로 제공됩니다.

## 왜 RepoPulse인가요?

별(star) 개수만으로는 프로젝트를 믿고 의존해도 되는지 알 수 없습니다.
별이 40,000개인데 지친 메인테이너 한 명뿐인 저장소도 있고, 별이 300개인데
매주 릴리스하는 건강하고 분산된 팀을 가진 저장소도 있습니다. 의존성을
제품에 도입하기 전, 또는 프로젝트에 시간을 기여하기 전에 정말 알고 싶은
것은 이것입니다.

- 아직 코드를 푸시하는 사람이 있나요?
- 커뮤니티가 실제로 참여하나요(fork, watcher), 아니면 별만 많나요?
- 열린 이슈가 프로젝트가 감당할 수 있는 속도보다 빠르게 쌓이고 있나요?
- 최고 기여자 한 명이 내일 사라지면 어떻게 되나요? (**버스 팩터 Bus Factor**)
- 릴리스가 규칙적이고 최근인가요?
- 합법적으로 사용할 수 있는 라이선스와 기본 문서가 있나요?

RepoPulse는 이 여섯 가지 질문에 한 화면에서 답하며, 채점 방법과 그 한계를
공개합니다([채점 방법](#채점-방법) 참조).

## 기능

- **입력 하나, 전체 분석** — `owner/repo`, 전체 GitHub URL, 추가 경로가
  붙은 URL(예: `/issues`), SSH 형식 `git@github.com:owner/repo`를 모두
  받습니다.
- **0~100 맥박 점수**와 빛나는 원형 게이지, 결론: *강하게 뛰는 중*(80+),
  *살아 있음*(60~79), *느려지는 중*(40~59), *꺼져 가는 중*(40 미만).
  아카이브된 저장소는 과거가 아무리 화려해도 총점이 25점으로 제한됩니다.
- **여섯 가지 가중 세부 점수**: 활동, 커뮤니티, 유지보수, 버스 팩터,
  릴리스, 문서와 라이선스 — 각각 막대, 공개된 가중치, 데이터 기반 설명을
  제공합니다.
- **쉬운 언어로 된 강점과 위험**을 투명한 규칙으로 실제 데이터에서
  생성합니다(아카이브됨? 한 명이 지배? 라이선스 없음? 이슈 적체?).
- **공유 가능한 결과 카드**(MOOKA 비주얼 아이덴티티), 원클릭 공유 문구
  복사와 X 공유 버튼 포함.
- **최근 분석 기록**을 SQLite에 저장해 홈에 표시하고, 결과를 1시간
  캐시해 반복 조회가 GitHub API 할당량을 소모하지 않습니다.
- **4개 언어 인터페이스**(영어, 아랍어 RTL, 중국어 간체, 한국어): 모든
  화면, 결론, 세부 점수, 강점/위험, 오류, 공유 문구가 번역되어 있고
  선택은 쿠키에 저장됩니다.
- **JSON API**(` /api/analyze`, `?lang=` 지원)로 프로그래밍 방식 사용 가능.
- 잘못된 입력, 없거나 비공개인 저장소, GitHub 속도 제한에 대한
  **친절한 오류 처리**.
- **작은 단일 바이너리**(release 빌드 약 7MB), 서버 렌더링 HTML,
  JavaScript 프레임워크 없음, 호스팅할 외부 자산 없음.

## 0.3.1 새 기능

- **전문적인 고정 헤더** — 모든 페이지에 콘텐츠 열 안에 고정 높이의
  유리 질감 앱 헤더가 생겼습니다(RTL/LTR 모두 사이드바를 가리지 않음).
  시작 쪽에는 페이지 아이콘·제목·한 줄 부제목이, 끝 쪽에는 버전 배지·
  GitHub 링크·언어 선택기가 하나의 정렬선 위에 놓이며 360px 너비에서도
  안전한 간격을 유지합니다.
- **언어 선택 드롭다운** — 기존 언어 링크 행이 제대로 된 셀렉트로
  바뀌었습니다. 지구본 아이콘 버튼이 현재 언어를 표시하고, 클릭하면
  English, العربية, 简体中文, 한국어 목록과 현재 언어의 체크 표시가 있는
  유리 메뉴가 열립니다. 키보드(방향키, Home/End, Escape, 바깥 클릭)를
  완전히 지원하며, 언어를 바꿔도 현재 페이지와 파라미터가 유지되고
  쿠키에 저장됩니다.

## 0.3.0 새 기능

- **Tailwind CSS v4 인터페이스** — 수작업 CSS에서 Tailwind로 마이그레이션:
  `@theme` 디자인 토큰(MOOKA 팔레트, 타입 스케일, 반경, 글로우 그림자,
  이름 있는 중단점), `@layer components` 재사용 컴포넌트(글래스 카드,
  버튼, 아이콘 타일, 내비게이션, 입력), 템플릿에서 유틸리티로 구성한
  레이아웃/간격/타이포그래피와 논리 속성 기반 완전한 RTL/LTR. 사용자
  지정 강조 색상은 CSS 변수(`@theme inline`)로 실시간 적용됩니다. 생성된
  `assets/tailwind.css`가 커밋·내장되어 `cargo run`에 Node가 필요 없고,
  템플릿 수정 후에는 `npm install && npm run build:css`를 실행하세요.
  92개 조합 브라우저 매트릭스(페이지 × 1440/1024/768/420/360px × 언어)로
  검증: 오버플로 0, 겹침 0.

## 0.2.1 새 기능

- **디자인 시스템 개편** — 전체 UI가 이제 하나의 숫자 그리드(8px 간격 스케일,
  통일된 카드 패딩, 고정된 행 높이)에서 파생되며
  [docs/DESIGN-CHECKLIST.md](docs/DESIGN-CHECKLIST.md)에 문서화되어 있습니다.
  카드 행은 가장자리와 높이를 공유하고, 표는 모바일에서 넘치지 않으며,
  사이드바 레이블은 더 이상 줄바꿈되지 않고, 모든 페이지를 네 가지 언어로
  1440/1024/768/420/360px에서 감사해 가로 스크롤이 없습니다.
- **수정** — 스타일이 적용된 404 페이지, 파비콘, 잘못된 내보내기 형식은 400 반환,
  `/healthz`가 실제 패키지 버전을 보고합니다.

## v2 (0.2.0) 새 기능

- **전문 사이드바** — 고정 내비게이션(분석 대시보드, 두 프로젝트 비교, 관심
  목록, 기록, 설정 및 브랜딩, 방법론, API)에 라인 아이콘과 명확한 활성
  상태를 갖췄습니다. 아랍어 RTL에서는 오른쪽, LTR 언어에서는 자동으로
  왼쪽에 위치하며 작은 화면에서는 메뉴 버튼 뒤로 접힙니다.
- **내 브랜드로 만들기(브랜드 맞춤 설정)** — **설정 및 브랜딩**에서 인스턴스를
  운영하는 누구나 자기 로고를 업로드하고(PNG/JPG/WebP/SVG, 최대 1MB, 파일
  시그니처로 형식 검증) 앱 이름과 태그라인을 바꾸고 실시간 미리보기로 기본/
  보조 강조 색상을 고를 수 있습니다. 브랜딩은 SQLite에 저장되어 모든
  페이지에 즉시 적용되며 기본 MOOKA 브랜딩으로 한 번에 재설정할 수 있습니다.
  참고: 맞춤 설정은 설치된 인스턴스에만 적용됩니다 — 아직 사용자 계정이
  없습니다.
- **두 프로젝트 비교**: 총 맥박과 여섯 가지 하위 점수를 한 표에 보여 주고
  기준마다 승자를 표시하며 점수 차이와 짧은 결론을 제공합니다.
- **관심 목록** — 저장소를 팔로우하고(결과 페이지나 수동으로 추가) 마지막
  점수와 확인 날짜를 보관하며 클릭 한 번으로 다시 분석하고 제거할 수
  있습니다.
- **전체 기록 페이지**: 검색, 정렬(최신/점수/이름), 항목 삭제, 전체 비우기.
- **내보내기**: 분석을 다운로드 가능한 **JSON** 또는 **CSV** 파일로, 공유
  문구 복사와 X 공유에 더해 제공합니다.
- **방법론 및 API 페이지**: 채점 가중치, 결론 구간, 솔직한 한계, 모든
  엔드포인트와 예시를 문서화합니다.
- **대시보드 통계**: 저장된 분석 수, 평균 맥박, 최고 프로젝트, 최근 활동.
- 위 모든 기능이 네 가지 언어로 완전히 번역되었고 언어 전환 시 현재
  페이지가 유지됩니다.

## 실제 예시

RepoPulse가 GitHub 실시간 데이터로 생성한 실제 분석입니다(2026년 12월).

| 저장소 | 맥박 | 결론 | 하이라이트 |
|---|---|---|---|
| [`gofiber/fiber`](https://github.com/gofiber/fiber) | **95/100** | 강하게 뛰는 중 | 활동 100, 커뮤니티 88, 유지보수 100, 버스 팩터 85(최고 기여자가 표본 기여의 약 30%), 릴리스 100(분석 시점 최신 `v3.8.0`), 문서와 라이선스 100(MIT). 눈에 띄는 위험 없음. |
| [`Zaneris/passenger`](https://github.com/Zaneris/passenger) | **76/100** | 살아 있음 | 젊고 활발한 프로젝트이지만 RepoPulse는 명시적으로 경고합니다: **기여자 한 명이 표본 기여의 약 98%를 차지합니다**(버스 팩터 세부 점수 8). 오늘은 건강하지만 그 사람이 멈추면 취약합니다. |

두 번째 행이 RepoPulse의 존재 이유입니다. 별과 활동만 보면 훌륭해 보이는
프로젝트도, *누가* 일을 하고 있는지 보기 전에는 드러나지 않는 구조적
위험을 안고 있을 수 있습니다.

## 채점 방법

이 점수는 **GitHub 공개 데이터만으로 산출한 추정값**입니다. 코드 품질,
보안, 사용 목적 적합성에 대한 판단이 아닙니다. 가중치는 고정되어 있고
공개되어 있습니다.

| 차원 | 가중치 | 계산 방식 |
|---|---|---|
| **활동** | 25% | 마지막 `push`의 최근성: 오늘 = 100, ≤7일 = 95, ≤30 = 85, ≤90 = 70, ≤180 = 50, ≤365 = 30, 그보다 오래 = 12. 아카이브 = 5. |
| **커뮤니티** | 20% | 별(최대 70점), fork(20), watcher/구독자(10)에 로그 스케일 적용 — 10 → 100개의 도약이 10,000 → 10,090보다 중요합니다. |
| **유지보수** | 15% | 커뮤니티 규모(별) 대비 열린 이슈: `100 − (open_issues / (stars + 50)) × 220`, 0~100으로 제한. |
| **버스 팩터** | 15% | 상위 100명 기여자 중 최고 기여자의 기여 비중: ≤20% = 100, ≤35% = 85, ≤50% = 65, ≤70% = 40, ≤90% = 20, 그 이상 = 8. "버스 팩터"란 몇 명이 사라지면 프로젝트가 멈추는지를 뜻하며, 한 명이 지배하면 팩터는 1입니다. |
| **릴리스** | 15% | 최근 30개 릴리스 중 공개된 릴리스 수(최대 45점, 20개에서 포화) + 최신 릴리스의 최근성(최대 55). 릴리스 없음 = 15. |
| **문서와 라이선스** | 10% | 라이선스 존재 35, 명확한 설명 20, topics 최대 20, 홈페이지/문서 링크 15, 감지된 언어 10. |

결론: **80+ 강하게 뛰는 중**, **60~79 살아 있음**, **40~59 느려지는 중**,
**40 미만 꺼져 가는 중**. 아카이브된 저장소는 총점이 25점으로 제한됩니다.

### 솔직한 한계

- 버스 팩터는 GitHub가 반환하는 **상위 100명 기여자**로 계산하며, 기여
  수는 GitHub 자체 수치입니다.
- GitHub의 `open_issues_count`에는 **pull request가 포함**되므로,
  유지보수는 순수한 버그 수가 아니라 적체 압력 신호입니다.
- 릴리스 채점은 **최근 30개 릴리스**만 봅니다.
- 새롭지만 훌륭한 프로젝트는 커뮤니티 점수가 낮게 나오고, 유명하지만
  버려진 프로젝트는 활동 점수와 아카이브 상한에 끌려 내려갑니다. 총점만이
  아니라 세부 점수를 보세요.

## 빠른 시작

요구 사항: [rustup](https://rustup.rs)으로 설치한 stable Rust.

```bash
git clone <this-repository>
cd repopulse
cargo run --release
# 그런 다음 http://localhost:8080 열기
```

또는 한 번 빌드한 뒤 바이너리를 실행하세요.

```bash
cargo build --release
./target/release/repopulse
```

홈페이지의 내장 예시(`gofiber/fiber`, `Zaneris/passenger`)로 바로
시험하거나 공개 저장소를 붙여 넣어 보세요.

### 설정

| 환경 변수 | 기본값 | 설명 |
|---|---|---|
| `PORT` | `8080` | 서버가 수신 대기하는 포트 |
| `DATABASE_PATH` | `repopulse.db` | 분석 기록과 캐시를 담는 SQLite 파일 |
| `GITHUB_TOKEN` | — (선택) | API 속도 제한을 시간당 60회에서 5,000회로 높이는 GitHub 토큰. 공개 데이터에는 특별한 권한이 필요 없습니다 |
| `GITHUB_API_BASE` | `https://api.github.com` | API 베이스 URL(예: GitHub Enterprise용) |

```bash
PORT=3000 GITHUB_TOKEN=ghp_xxx ./target/release/repopulse
```

**속도 제한:** 토큰이 없으면 GitHub는 IP당 시간당 60회 요청을 허용합니다.
새 분석 하나에 요청 3회(저장소, 기여자, 릴리스)가 들고, 결과는 1시간
캐시되어 반복 조회는 무료입니다. 개인 사용을 넘어서면 `GITHUB_TOKEN`을
설정하세요.

## Docker

```bash
docker build -t repopulse .
docker run -p 8080:8080 -v repopulse-data:/data -e GITHUB_TOKEN=ghp_xxx repopulse
```

이미지는 멀티 스테이지입니다. Rust로 빌드하고 Debian slim에서 비루트
사용자로 실행하며, SQLite 데이터베이스는 `/data` 볼륨에 있고 `/healthz`
헬스체크가 포함되어 있습니다.

## API

### `GET /api/analyze?repo=owner/repo&lang=ko`

전체 분석을 JSON으로 반환합니다. 선택 매개변수 `lang`(`en`, `ar`, `zh`,
`ko`)은 모든 텍스트 필드(결론, 세부 점수 제목/설명, 강점, 위험, 공유
문구, 오류)를 현지화합니다. 없으면 쿠키 / `Accept-Language`에서 언어를
결정하고, 없으면 아랍어로 대체됩니다. 요청 예시:

```bash
curl "http://localhost:8080/api/analyze?repo=gofiber/fiber"
```

`lang=ar`의 축약된 응답 예시(필드명과 구조는 정확하며, 텍스트 값은
요청한 언어를 따릅니다).

```json
{
  "repo": {
    "full_name": "gofiber/fiber",
    "html_url": "https://github.com/gofiber/fiber",
    "description": "⚡️ Express inspired web framework written in Go",
    "language": "Go",
    "stargazers_count": 40771,
    "forks_count": 2240,
    "subscribers_count": 298,
    "open_issues_count": 27,
    "archived": false,
    "license": { "name": "MIT License", "spdx_id": "MIT" },
    "topics": ["go", "fiber", "framework"]
  },
  "score": 95,
  "verdict": "نابض بقوة",
  "verdict_detail": "…",
  "subscores": [
    { "key": "activity",    "title": "النشاط",            "score": 100, "weight": 25, "detail": "…" },
    { "key": "community",   "title": "المجتمع",           "score": 88,  "weight": 20, "detail": "…" },
    { "key": "maintenance", "title": "الصيانة",           "score": 100, "weight": 15, "detail": "…" },
    { "key": "bus",         "title": "عامل الحافلة",      "score": 85,  "weight": 15, "detail": "…" },
    { "key": "releases",    "title": "الإصدارات",         "score": 100, "weight": 15, "detail": "…" },
    { "key": "docs",        "title": "التوثيق والرخصة",   "score": 100, "weight": 10, "detail": "…" }
  ],
  "strengths": ["…"],
  "risks": [],
  "top_contributor": "ReneWerner87",
  "top_contributor_share": 0.30,
  "contributors_sampled": 100,
  "releases_count": 30,
  "latest_release": "v3.8.0",
  "share_text": "…",
  "analyzed_at": 1797480000,
  "cached": false
}
```

오류 시 `{"error": "…"}` 본문과 적절한 HTTP 상태 코드를 반환합니다
(400 잘못된 입력, 404 저장소 없음/비공개, 429/403 속도 제한).

### 라우트

| 라우트 | 설명 |
|---|---|
| `GET /` | 홈: 분석 폼, 예시, 최근 분석 |
| `GET /analyze?repo=owner/repo` | 분석 결과 페이지 |
| `POST /analyze` | 폼 필드 `repo`로 같은 결과 |
| `GET /api/analyze?repo=owner/repo` | 전체 분석을 JSON으로 |
| `GET /healthz` | `{"status":"ok","service":"repopulse"}` |
| `GET /assets/logo.png` | MOOKA 로고(바이너리에 내장) |
| `GET /compare?a=owner/repo&b=owner/repo` | 두 프로젝트 나란히 비교 페이지 |
| `GET /watchlist` · `POST /watchlist/add` · `POST /watchlist/remove` | 관심 목록 |
| `GET /history?q=&sort=` · `POST /history/delete` · `POST /history/clear` | 검색/정렬/삭제를 갖춘 전체 기록 |
| `GET /settings` · `POST /settings` (multipart) | 브랜드 맞춤 설정: 로고 업로드, 앱 이름, 태그라인, 강조 색상 |
| `POST /settings/reset` · `POST /settings/logo/reset` | 브랜딩 재설정 / 기본 로고 복원 |
| `GET /methodology` · `GET /api-docs` | 방법론 및 API 문서 페이지 |
| `GET /export?repo=owner/repo&format=json\|csv` | 분석을 JSON/CSV 파일로 다운로드 |
| `GET /assets/custom-logo` | 업로드된 사용자 로고(없으면 기본 로고) |

## 기술 스택

- **[Rust](https://www.rust-lang.org/)**(stable, edition 2021) — UI부터
  서버까지 전체 애플리케이션.
- **[Axum](https://github.com/tokio-rs/axum) 0.8** + **[Tokio](https://tokio.rs/)**
  — HTTP 서버와 라우팅.
- **[reqwest](https://github.com/seanmonstar/reqwest)**(rustls) — GitHub
  REST API 클라이언트, 시스템 프록시와 네이티브 루트 인증서 지원.
- **[rusqlite](https://github.com/rusqlite/rusqlite)**(번들 SQLite) —
  분석 기록과 1시간 결과 캐시. 별도 데이터베이스 서버 불필요.
- **[Tailwind CSS](https://tailwindcss.com/) v4** — 디자인 토큰, 컴포넌트,
  유틸리티 템플릿; 생성 CSS가 내장되어 런타임에 Node 불필요.
- **serde / serde_json / chrono** — 데이터 모델링과 시간 처리.
- 손으로 그린 인라인 SVG 라인 아이콘을 곁들인 서버 렌더링 HTML. MOOKA
  로고는 바이트 배열로 바이너리에 내장되어(`src/logo.rs`) 저장소와 배포
  모두 바이너리 자산이 없습니다.

## 프로젝트 구조

```
repopulse/
├── Cargo.toml
├── Dockerfile
├── LICENSE
├── CONTRIBUTING.md
├── README.md            # English
├── README.ar.md         # العربية
├── README.zh-CN.md      # 简体中文
├── README.ko.md         # 한국어 (이 파일)
├── assets/
│   ├── input.css        # Tailwind v4 소스: @theme 토큰과 컴포넌트
│   └── tailwind.css     # 생성된 CSS(커밋·바이너리 내장)
├── package.json         # Tailwind CLI 도구(build:css)
└── src/
    ├── main.rs          # 서버와 라우트 (Axum + Tokio)
    ├── github.rs        # GitHub REST API 클라이언트와 오류 매핑
    ├── scoring.rs       # 채점 로직, 결론, 규칙 + 단위 테스트
    ├── i18n.rs          # 영어/아랍어/중국어/한국어 전체 텍스트
    ├── db.rs            # SQLite: 기록과 캐시
    ├── models.rs        # 데이터 모델
    ├── views.rs         # 서버 렌더링 HTML + 인라인 SVG 아이콘
    └── logo.rs          # 바이트 배열로 내장된 MOOKA 로고
```

## 테스트

```bash
cargo test
```

단위 테스트는 저장소 입력 파싱(허용되는 모든 형식과 잘못된 입력), 결론
구간, 건강한 저장소의 높은 점수, 아카이브된 저장소의 낮은 점수, 단일
기여자 버스 팩터 위험을 다룹니다.

## 기여

이슈와 pull request를 환영합니다 — [CONTRIBUTING.md](CONTRIBUTING.md)를
보세요. 영어, 아랍어, 중국어, 한국어 기여 모두 가능합니다. 특히 환영하는
아이디어: 추가 건강 신호, 근거 있는 채점 방법 개선, UI 현지화.

## 라이선스

[MIT](LICENSE) © 2026 Mooka-Mooka.

---

**MOOKA · Web Developer** 아이덴티티로 만들었습니다. 한 번에 하나의
오픈소스 프로젝트를 소개하는 아랍어 오픈소스 스포트라이트 시리즈의
일부입니다. RepoPulse는 그 시리즈가 매일 던지는 질문 뒤에 있는
도구입니다. *이 프로젝트는 살아 있는가, 믿어도 되는가?*
