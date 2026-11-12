// Median, quartiles and extremes of a list of milliseconds, the same way as `unifil_perf::stats`.
export function stats(ms) {
  const s = [...ms].sort((a, b) => a - b);
  if (!s.length) return null;
  const at = (q) => {
    const pos = q * (s.length - 1);
    const lo = Math.floor(pos), hi = Math.ceil(pos);
    return s[lo] + (s[hi] - s[lo]) * (pos - lo);
  };
  const r = (x) => Math.round(x * 100) / 100;
  return { n: s.length, median: r(at(0.5)), min: r(s[0]), max: r(s[s.length - 1]), q1: r(at(0.25)), q3: r(at(0.75)) };
}
