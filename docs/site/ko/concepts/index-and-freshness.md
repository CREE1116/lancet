---
nav_title: "인덱스(LANCET05) & 최신성"
title: "LANCET05 트라이그램 LSM 인덱스와 최신성 모델"
description: "LANCET05 바이너리 포맷, 제로카피 mmap, 건전한 트라이그램 컴파일, 4종 메타데이터, racy 창, 컴팩션."
lede: "상주 데몬 없이도 40바이트 헤더 O(1) mmap과 racy-timestamp 방어로 Scan == Auto를 보장하는 원리."
keywords: "lancet04 segment mmap 트라이그램 q-gram mtime ctime inode racy window flag_racy compact windows"
source: "https://github.com/CREE1116/lancet/blob/main/docs/why-one-tool.ko.md"
---
백그라운드 워처가 따라잡기를 기다리거나 인덱스 캐시만으로 근사 결과를 돌려주는 도구와 달리, Lancet은 데몬 없는 불변 **LSM 트라이그램 인덱스(`LANCET05`)** 위에서 단 하나의 불변식 **`Scan == Auto`**를 보장합니다.

![Linux v6.12에서 인덱스 쿼리가 91%를 건너뛰며 정확한 결과를 내는 과정.](diagram:pipeline.ko.svg "Linux v6.12(86,218개 파일)에서 `"spin_lock"` `auto` 모드 실측: 7,814개만 열어(9.1%) 7,073개(8.2%) 정확히 일치.")

## 건전한 트라이그램 컴파일 {#trigram-lowering}

리터럴, 정규식 HIR 분기, AST 패턴 리터럴, `refs` 식별자, `refs --rank` 글롭 리터럴은 필수 바이트 트라이그램 논리식으로 컴파일됩니다. 조건을 뽑을 수 없으면(예: `\w+`) 모든 파일이 후보가 됩니다. 필수 트라이그램이 없는 파일은 논리적으로 매치할 수 없으므로 건너뛰어도 **누락이 0건**이며, 남은 모든 후보는 풀스캔과 완전히 동일한 평가기로 검증됩니다.

트라이그램은 소문자로 접어 저장해서 키 하나로 대소문자 무시 검색도 처리합니다. ASCII 대문자가 든 트라이그램은 **대소문자 그대로인 키**(비트 24 표시)도 저장하고, 대소문자를 구분하는 정규식은 이 키를 요구합니다. 그래서 대소문자를 구분하는 `PM_RESUME`을 `res`, `sum`, `ume`만으로 거르지 않습니다(Linux v6.12 후보 파일 3,283개 → 283개, `--trust-index` 41 → 9 ms). 대신 인덱스가 약 30% 커집니다.

## 디스크 LANCET05 바이너리 구조 & 제로카피 mmap {#segment-format}

`PATH/.lancet`(또는 상위 디렉터리 자동 탐색, `--index-dir`로 변경 가능) 안에 `manifest.json`과 불변 세그먼트(`seg-NNNNNN.wseg`)가 저장됩니다:

```text title="LANCET05 바이너리 레이아웃 (src/index/segment.rs)"
header (40 B):  "LANCET05" | ndocs:u32 | nkeys:u32 | doc_offs_off:u64 | keys_off:u64 | post_off:u64
doc_offs:       (ndocs + 1) * u32 오프셋 (docs_off 기준)
docs:           문서별(상대 UTF-8 순): mtime_ns:u64 | size:u64 | ctime_ns:u64 | ino:u64 | flags:u8 | rel_utf8
keys:           nkeys * (key:u32 | off:u32) + sentinel_end_off:u32 (정렬: 접은 트라이그램, 그다음 비트 24가 켜진 대소문자 키)
postings:       varint(count) + delta-varint 문서 ID
```

`Segment::open`은 40바이트 헤더만 검사하므로 파일 수와 무관하게 **힙 할당 0, O(1)**으로 열립니다. 문서별 플래그는 `FLAG_BINARY(1)`, `FLAG_ERROR(2)`, `FLAG_OVERSIZE(4, > 64 MiB — 쿼리 시 mmap 스트리밍)`, `FLAG_RACY(8)`를 기록합니다.

## 4종 메타데이터 + Racy-Timestamp 방어 {#freshness}

![인덱스 수명주기: 초기 빌드, 매 쿼리 stat 대조, 증분 세그먼트, 컴팩션.](diagram:index-lifecycle.ko.svg "auto 모드는 데몬 없이도 방금 수정되거나 새로 생긴 파일을 즉시 감지합니다.")

왜 `(mtime, size)`만으로는 불충분할까요? `cp -p`, `tar`, 같은 길이 수정은 둘 다 그대로 둘 수 있습니다. Unix/macOS에서 Lancet은 **`(mtime_ns, size, ctime_ns, ino)`** 4가지를 모두 기록하고 Git의 **racy-timestamp 창**을 적용합니다:

- **적응형 racy 창:** 최대 4,096개 파일의 나노초 타임스탬프를 표본 검사해, 세밀한 파일시스템(APFS, ext4, NTFS)에서는 `100 ms`, 거친 타임스탬프(HFS+, ext3, FAT)에서는 `2 s` 창 안에 들어온 파일에 `FLAG_RACY`를 찍어 캐시를 믿지 않고 항상 라이브 검증합니다.

> [!WARNING] Windows 플랫폼의 정직한 한계
> Windows에서 Rust 표준 라이브러리는 `mtime`과 `size`만 안정적으로 노출합니다(`ctime_ns`, `ino`는 `0`). 따라서 Windows에서 파일 크기와 `mtime`을 함께 유지한 채 덮어쓰는 경우 `lancet index` 또는 `--no-index`를 실행해야 합니다.

**auto 모드가 잡는 것과 놓칠 수 있는 것.** 평범한 편집, `git checkout`/`git stash`(파일을 새로 쓰므로 mtime과 ctime이 바뀜), 예전 mtime을 되돌리는 도구(`cp -p`, `tar -x`, `rsync -t`, ctime은 여전히 바뀜)는 모두 잡습니다. 놓칠 수 있는 경우는 위의 Windows 경우, ctime/inode를 고정값이나 재사용 값으로 주는 파일 시스템(일부 네트워크·FUSE·FAT 마운트, Windows와 같은 경우이며 클라이언트와 서버 시계가 다르면 racy 구간이 너무 짧을 수 있음), 그리고 의도적으로 디스크를 확인하지 않는 `--trust-index`입니다. 이럴 때는 변경 뒤 `lancet index`를 실행하거나 `--no-index`를 쓰세요.

## 동작 모드, 증분 동기화 & 자동 컴팩션 {#compaction}

- **`auto` (기본값):** 메타데이터 stat 순회(8.7만 파일 약 100 ms) + 바뀐 파일만 라이브 스캔.
- **`--trust-index`:** stat 순회를 생략하고 `.lancet`만 신뢰(Linux 커널 약 40 ms, 0건 시 2~3 ms); `lancet index` 전의 미반영 수정은 누락될 수 있습니다.
- **`--no-index`:** 인덱스를 무시하고 디스크 전체를 직접 스캔합니다.
- **LSM 컴팩션:** 증분 `lancet index`는 새 세그먼트와 삭제 툼스톤을 `manifest.json.tmp` 원자적 rename으로 반영합니다. 세그먼트가 `COMPACT_MAX_SEGMENTS = 6`을 넘거나 죽은 문서가 `COMPACT_MIN_DEAD = 32` 이상이면 자동 병합하며 `--compact` / `--rebuild`로 수동 실행도 가능합니다.
- **업그레이드:** 예전 lancet이 만든 인덱스는 캐시이므로, 업그레이드 후 첫 검색이 그 자리에서 한 번 다시 빌드하고 stderr에 알립니다(잠금을 잡고 한 번만, 동시에 돈 다른 검색은 그동안 스캔). 더 *새* lancet이 만든 인덱스는 건드리지 않습니다. `--index-dir`로 지정한 인덱스는 `lancet index`가 다시 빌드합니다.
