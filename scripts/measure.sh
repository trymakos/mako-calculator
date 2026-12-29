#!/usr/bin/env bash
# Measures Mako Calculator idle RSS and CPU on Linux after a 3.5 s settle.
#
# Method notes:
# - The current Linux host has no equivalent of the Windows 2 s idle trim, so
#   this measures an idle window after SETTLE_MS without a trim; RSS is not
#   directly comparable to the trimmed Windows WorkingSet.
# - Close path: sends SIGTERM. Under Xvfb (no window manager) the app has no
#   WM close request path, so exit status 143 (terminated by SIGTERM) is the
#   documented accepted termination; exit status 0 is also accepted. Any other
#   status, or needing SIGKILL, fails the run.
# - Requires an X11/Wayland display; for headless machines use:
#     xvfb-run -a bash scripts/measure.sh
# Build first (or set BUILD=1), run from the repository root.
set -euo pipefail

cd "$(dirname "$0")/.."

die() { echo "$*" >&2; exit 2; }

EXE="${EXE:-target/release/mako-calculator}"
SETTLE_MS="${SETTLE_MS:-3500}"
SAMPLE_SECONDS="${SAMPLE_SECONDS:-10}"
RUNS="${RUNS:-2}"
BUILD="${BUILD:-0}"

[[ "$RUNS" =~ ^[1-9][0-9]*$ ]] || die "RUNS must be a positive integer (got '$RUNS')"
[[ "$SETTLE_MS" =~ ^[0-9]+$ ]] || die "SETTLE_MS must be an integer between 100 and 60000 (got '$SETTLE_MS')"
(( SETTLE_MS >= 100 && SETTLE_MS <= 60000 )) || die "SETTLE_MS must be between 100 and 60000 (got '$SETTLE_MS')"
[[ "$SAMPLE_SECONDS" =~ ^[0-9]+$ ]] || die "SAMPLE_SECONDS must be an integer between 1 and 300 (got '$SAMPLE_SECONDS')"
(( SAMPLE_SECONDS >= 1 && SAMPLE_SECONDS <= 300 )) || die "SAMPLE_SECONDS must be between 1 and 300 (got '$SAMPLE_SECONDS')"

CLK_TCK="$(getconf CLK_TCK)"
CORES="$(nproc)"

if [[ "$BUILD" == "1" ]]; then
  cargo build --release -p calc-app
fi
if [[ ! -x "$EXE" ]]; then
  die "Executable not found: $EXE (build first or run BUILD=1 bash scripts/measure.sh)"
fi
if [[ -z "${DISPLAY:-}" && -z "${WAYLAND_DISPLAY:-}" ]]; then
  die "No DISPLAY/WAYLAND_DISPLAY. Run in a desktop session or with: xvfb-run -a bash scripts/measure.sh"
fi

read_rss_kb() { awk '/^VmRSS:/ { print $2 }' "/proc/$1/status"; }
read_peak_kb() { awk '/^VmHWM:/ { print $2 }' "/proc/$1/status"; }
read_rss_anon_kb() { awk '/^RssAnon:/ { print $2 }' "/proc/$1/status"; }
read_cpu_ticks() {
  local rest
  rest="$(sed 's/^.*) //' "/proc/$1/stat")"
  awk '{ print $12 + $13 }' <<<"$rest"
}
to_mb() { awk -v kb="$1" 'BEGIN { printf "%.2f", kb / 1024.0 }'; }
to_seconds() { awk -v ms="$1" 'BEGIN { printf "%.3f", ms / 1000.0 }'; }

pid=""
cleanup() {
  if [[ -n "${pid:-}" ]] && kill -0 "$pid" 2>/dev/null; then
    kill -KILL "$pid" 2>/dev/null || true
    for _ in $(seq 1 20); do
      if ! kill -0 "$pid" 2>/dev/null; then break; fi
      sleep 0.1
    done
    if kill -0 "$pid" 2>/dev/null; then
      echo "cleanup: could not stop leftover process $pid" >&2
    else
      echo "cleanup: killed leftover process $pid" >&2
    fi
    wait "$pid" 2>/dev/null || true
  fi
  pid=""
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

echo "Mako Calculator idle measurement (Linux, no idle trim)"
echo "exe=$EXE"
echo "binary_bytes=$(stat -c %s "$EXE") binary_sha256=$(sha256sum "$EXE" | awk '{ print $1 }')"
echo "os=$(uname -srm) logical_processors=$CORES settle_ms=$SETTLE_MS sample_seconds=$SAMPLE_SECONDS runs=$RUNS"

failed=0
forced_total=0
result_lines=()

for ((run = 1; run <= RUNS; run++)); do
  "$EXE" >/dev/null 2>&1 &
  pid=$!

  sleep "$(to_seconds "$SETTLE_MS")"
  if ! kill -0 "$pid" 2>/dev/null; then
    echo "run=$run failed: process exited before measurement" >&2
    failed=1
    wait "$pid" 2>/dev/null || true
    pid=""
    continue
  fi

  ws_settle_kb="$(read_rss_kb "$pid")"
  rss_anon_settle_kb="$(read_rss_anon_kb "$pid")"
  peak_kb="$(read_peak_kb "$pid")"
  cpu0="$(read_cpu_ticks "$pid")"
  t0="$(date +%s%N)"

  sleep "$SAMPLE_SECONDS"
  if ! kill -0 "$pid" 2>/dev/null; then
    echo "run=$run failed: process exited during measurement" >&2
    failed=1
    wait "$pid" 2>/dev/null || true
    pid=""
    continue
  fi

  ws_end_kb="$(read_rss_kb "$pid")"
  rss_anon_end_kb="$(read_rss_anon_kb "$pid")"
  cpu1="$(read_cpu_ticks "$pid")"
  t1="$(date +%s%N)"

  cpu_s="$(awk -v a="$cpu0" -v b="$cpu1" -v hz="$CLK_TCK" 'BEGIN { printf "%.4f", (b - a) / hz }')"
  elapsed="$(awk -v a="$t0" -v b="$t1" 'BEGIN { printf "%.3f", (b - a) / 1e9 }')"
  pct_one="$(awk -v c="$cpu_s" -v e="$elapsed" 'BEGIN { if (e > 0) printf "%.3f", c / e * 100.0; else print "0.000" }')"
  pct_total="$(awk -v c="$cpu_s" -v e="$elapsed" -v n="$CORES" 'BEGIN { if (e > 0 && n > 0) printf "%.3f", c / (e * n) * 100.0; else print "0.000" }')"

  forced=0
  kill -TERM "$pid" 2>/dev/null || true
  for _ in $(seq 1 50); do
    if ! kill -0 "$pid" 2>/dev/null; then break; fi
    sleep 0.1
  done
  if kill -0 "$pid" 2>/dev/null; then
    kill -KILL "$pid" 2>/dev/null || true
    forced=1
    forced_total=1
  fi

  set +e
  wait "$pid"
  exit_status=$?
  set -e
  pid=""

  clean_close=0
  case "$exit_status" in
    0) clean_close=1 ;;
    143) clean_close=0 ;;
    *) failed=1; echo "run=$run failed: unexpected exit status $exit_status (expected 0 or 143/SIGTERM)" >&2 ;;
  esac

  ws_settle_mb="$(to_mb "$ws_settle_kb")"
  ws_end_mb="$(to_mb "$ws_end_kb")"
  rss_anon_settle_mb="$(to_mb "$rss_anon_settle_kb")"
  rss_anon_end_mb="$(to_mb "$rss_anon_end_kb")"
  peak_mb="$(to_mb "$peak_kb")"
  echo "run=$run working_set_after_settle_mb=$ws_settle_mb working_set_after_sample_mb=$ws_end_mb rss_anon_after_settle_mb=$rss_anon_settle_mb rss_anon_after_sample_mb=$rss_anon_end_mb peak_working_set_mb=$peak_mb cpu_seconds=$cpu_s cpu_pct_one_core=$pct_one cpu_pct_total=$pct_total forced_close=$forced exit_status=$exit_status clean_close=$clean_close"
  result_lines+=("$ws_end_mb $cpu_s $pct_one $pct_total")
done

if (( failed || forced_total )) || [[ "${#result_lines[@]}" -ne "$RUNS" ]]; then
  echo "RESULT: FAIL"
  exit 1
fi

summary="$(printf '%s\n' "${result_lines[@]}" | awk '
  NR == 1 { ws_min = $1; ws_max = $1; ws_sum = 0; cpu_max = $2; one_max = $3; total_max = $4 }
  {
    if ($1 < ws_min) ws_min = $1
    if ($1 > ws_max) ws_max = $1
    ws_sum += $1
    if ($2 > cpu_max) cpu_max = $2
    if ($3 > one_max) one_max = $3
    if ($4 > total_max) total_max = $4
  }
  END {
    printf "summary idle_working_set_mb min=%.2f max=%.2f avg=%.2f cpu_seconds_max=%.4f cpu_pct_one_core_max=%.3f cpu_pct_total_max=%.3f", ws_min, ws_max, ws_sum / NR, cpu_max, one_max, total_max
  }')"
ws_max="$(printf '%s\n' "${result_lines[@]}" | awk 'NR == 1 || $1 > m { m = $1 } END { print m }')"
within20="$(awk -v m="$ws_max" 'BEGIN { print (m < 20.0 ? "True" : "False") }')"
echo "$summary within_20mb_target=$within20"
echo "RESULT: OK"
