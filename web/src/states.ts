/**
 * Crushed stone sold or used in 2025, by state: USGS Mineral Industry Surveys, second quarter 2026, Table 2.
 * Thousand metric tons, and thousand dollars at the plant. The survey calls its 2025 values estimates.
 * `null` is a figure USGS withheld. Column and row place the state on a tile map.
 */
export const STATES: [code: string, name: string, col: number, row: number, kt: number | null, kusd: number | null][] = [
  ["AK", "Alaska", 0, 0, 485, 7830],
  ["ME", "Maine", 10, 0, 4100, 60900],
  ["VT", "Vermont", 9, 1, 4180, 78400],
  ["NH", "New Hampshire", 10, 1, 4810, 80200],
  ["WA", "Washington", 0, 2, 13500, 229000],
  ["ID", "Idaho", 1, 2, 5100, 38800],
  ["MT", "Montana", 2, 2, 2930, 45700],
  ["ND", "North Dakota", 3, 2, 94, 4600],
  ["MN", "Minnesota", 4, 2, 9670, 106000],
  ["IL", "Illinois", 5, 2, 50900, 736000],
  ["WI", "Wisconsin", 6, 2, 25300, 326000],
  ["MI", "Michigan", 7, 2, 28900, 352000],
  ["NY", "New York", 8, 2, 43800, 753000],
  ["RI", "Rhode Island", 9, 2, 2450, 31400],
  ["MA", "Massachusetts", 10, 2, 10800, 240000],
  ["OR", "Oregon", 0, 3, 22800, 334000],
  ["NV", "Nevada", 1, 3, 10000, 139000],
  ["WY", "Wyoming", 2, 3, 8460, 65700],
  ["SD", "South Dakota", 3, 3, 7600, 72800],
  ["IA", "Iowa", 4, 3, 30900, 313000],
  ["IN", "Indiana", 5, 3, 54800, 767000],
  ["OH", "Ohio", 6, 3, 72300, 1170000],
  ["PA", "Pennsylvania", 7, 3, 83400, 1880000],
  ["NJ", "New Jersey", 8, 3, 17100, 394000],
  ["CT", "Connecticut", 9, 3, 9080, 163000],
  ["CA", "California", 0, 4, 40600, 707000],
  ["UT", "Utah", 1, 4, 12100, 154000],
  ["CO", "Colorado", 2, 4, 12300, 163000],
  ["NE", "Nebraska", 3, 4, null, null],
  ["MO", "Missouri", 4, 4, 91700, 846000],
  ["KY", "Kentucky", 5, 4, 53800, 799000],
  ["WV", "West Virginia", 6, 4, 14400, 231000],
  ["VA", "Virginia", 7, 4, 52500, 1410000],
  ["MD", "Maryland", 8, 4, 24800, 418000],
  ["DE", "Delaware", 9, 4, null, null],
  ["AZ", "Arizona", 1, 5, 11900, 183000],
  ["NM", "New Mexico", 2, 5, 2970, 52500],
  ["KS", "Kansas", 3, 5, 16000, 179000],
  ["AR", "Arkansas", 4, 5, 32600, 432000],
  ["TN", "Tennessee", 5, 5, 61600, 1530000],
  ["NC", "North Carolina", 6, 5, 62700, 1810000],
  ["SC", "South Carolina", 7, 5, 34100, 877000],
  ["OK", "Oklahoma", 3, 6, 41000, 477000],
  ["LA", "Louisiana", 4, 6, null, null],
  ["MS", "Mississippi", 5, 6, 2180, 108000],
  ["AL", "Alabama", 6, 6, 40000, 765000],
  ["GA", "Georgia", 7, 6, 59500, 1690000],
  ["HI", "Hawaii", 0, 7, 5820, 160000],
  ["TX", "Texas", 3, 7, 192000, 3600000],
  ["FL", "Florida", 8, 7, 81500, 1690000],
];
/** Dollars a metric ton at the plant. */
export const perTonne = (kt: number | null, kusd: number | null) => (kt && kusd ? kusd / kt : null);
/** How strongly to colour a state, from 0 to 1. Prices above $32 a ton all get the strongest colour. */
export const heat = (v: number | null, measure: "price" | "tons") =>
  v === null ? 0 : measure === "price" ? Math.min(1, Math.max(0, (v - 7) / 25)) : Math.sqrt(v / 192_000_000);
