// Coin amounts for labels: 1.25B, 3.40M, 12.5K, 500. The unit limits are where the smaller unit would round up to 1000.
export function formatCoins(n) {
  if (n >= 999_995_000) return `${(n / 1e9).toFixed(2)}B`;
  if (n >= 999_950) return `${(n / 1e6).toFixed(2)}M`;
  if (n >= 1e3) return `${(n / 1e3).toFixed(1)}K`;
  return `${Math.round(n)}`;
}
