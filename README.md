# rhwp-tauri

`rhwp` Rust 코어를 Tauri 백엔드에 직접 통합한 데스크톱 앱입니다.

## 포함 범위
- Tauri 백엔드에서 `rhwp::DocumentCore`를 직접 로드/렌더링/저장
- HWP/HWPX 열기
- 페이지 SVG 렌더링
- 문단 텍스트 삽입
- HWP/HWPX 저장
- 전체 페이지 SVG 일괄 내보내기

## 실행

### 프런트엔드 의존성 설치
```bash
npm install
```

### 개발 실행
```bash
npm run tauri:dev
```

### 체크
```bash
cargo check --manifest-path src-tauri/Cargo.toml
```
