#!/usr/bin/env bash
# Test layout rules for the Rust sources under crates/ (run from anywhere):
#   1. every source file `<name>.rs` has its colocated `<name>.test.rs`;
#   2. no source file carries inline tests: the only hook is
#      `#[cfg(test)] #[path = "<name>.test.rs"] mod tests;`;
#   3. `mod.rs` only declares modules and re-exports: it holds no items of its own.
# mod.rs, lib.rs, build.rs, examples and integration tests are exempt from rule 1.
set -u
cd "$(git rev-parse --show-toplevel)" || exit 2
fail=0
while IFS= read -r f; do
  base=${f##*/}
  case $f in *.test.rs | */tests/* | */examples/*) continue ;; esac
  if bad=$(grep -nE '^\s*#\[test\]|^\s*mod\s+tests\s*\{|^\s*#\[cfg\(test\)\]\s*mod\s+\w+\s*\{' "$f"); then
    while IFS= read -r l; do
      echo "::error file=$f,line=${l%%:*}::inline test code; move it to ${base%.rs}.test.rs"
    done <<<"$bad"
    fail=1
  fi
  case $base in
    mod.rs)
      if bad=$(grep -nE '^\s*(pub(\([a-z]+\))?\s+)?(async\s+)?(unsafe\s+)?(fn|struct|enum|impl|trait|static|const)\b' "$f"); then
        echo "::error file=$f,line=${bad%%:*}::mod.rs may only re-export; move the code to its own file"
        fail=1
      fi
      continue ;;
    lib.rs | build.rs) continue ;;
  esac
  if [[ ! -f "${f%.rs}.test.rs" ]]; then
    echo "::error file=$f::missing colocated ${base%.rs}.test.rs"
    fail=1
  fi
done < <(git ls-files 'crates/*.rs')
((fail)) || echo "✅ test layout is fine"
exit $fail
