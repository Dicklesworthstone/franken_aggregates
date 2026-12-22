/**
 * Published numbers that shape the machines on the site or that a run is checked against, each with the
 * paper it comes from and its place in it. Models read them from here, so a number is written once.
 * What nobody publishes is an estimate of ours and says how it was made.
 */
export interface Paper {
  title: string;
  by: string;
  url: string;
  /** Day it was read, and the first sixteen digits of its SHA-256 then. */
  read: string;
  sha?: string;
}
export const PAPERS = {
  cat980: {
    title: "980 Wheel Loader Technical Specifications, AEXQ3862-01, January 2025",
    by: "Caterpillar",
    url: "https://www.zeppelin.cz/fileadmin/helios_files/JPG/ToM/WLMD/980/980-14B_AEXQ3862-01_Tech_Spec_01-2025.pdf",
    read: "2026-12-22",
    sha: "28e5c5d6ccbc6fde",
  },
  metso: {
    title: "Nordberg C Series jaw crushers, brochure 4226-04-24",
    by: "Metso",
    url: "https://metso.com/globalassets/portfolio/nordberg-series/brochure-nordberg-c-series-4226-04-24-en-agg-no-ppp-pdf.pdf",
    read: "2026-12-22",
    sha: "28ad0550c68f62d4",
  },
  fmvss121: {
    title: "49 CFR 571.121, Air brake systems",
    by: "U.S. Department of Transportation",
    url: "https://www.law.cornell.edu/cfr/text/49/571.121",
    read: "2026-12-22",
    sha: "92baff1bbce05a1d",
  },
  x15: {
    title: "X15 Efficiency Series, 2020, brochure",
    by: "Cummins",
    url: "https://mart.cummins.com/imagelibrary/data/assetfiles/0032306.pdf",
    read: "2026-12-22",
    sha: "70cd51ced3539489",
  },
  endurant: {
    title: "Endurant HD automated transmission",
    by: "Eaton Cummins, for Freightliner",
    url: "https://xr793.com/wp-content/uploads/2022/09/2020-Freightliner-Eaton-Endurant-Transmission.pdf",
    read: "2026-12-22",
    sha: "ef218430dad21539",
  },
  toyo: {
    title: "Commercial truck tires: load limits and tire dimensions, 2021",
    by: "Toyo Tires",
    url: "https://www.toyotires.com/media/4428/2021_commerical_loadlimits_tiredimensions_v8.pdf",
    read: "2026-12-22",
    sha: "e71ae5107a7b4ef8",
  },
  osm2003: {
    title: "Comparative Study of Structure Response to Coal Mine Blasting",
    by: "Aimone-Martin and others, for the U.S. Office of Surface Mining",
    url: "https://files.dep.state.pa.us/mining/BureauOfMiningPrograms/BMPPortalFiles/Blasting_Research_Papers/OSM%20Reports/2003%20Aimone-%20Structure%20Response%202003.pdf",
    read: "2026-12-22",
    sha: "46aed1c84b2d1114",
  },
  bulletin656: {
    title: "Blasting Vibrations and Their Effects on Structures, Bulletin 656, 1971",
    by: "Nicholls, Johnson and Duvall, U.S. Bureau of Mines",
    url: "https://www.resolutionmineeis.us/sites/default/files/references/nicholls-johnson-duvall-1971.pdf",
    read: "2026-12-22",
    sha: "60da24ddbdf25fdb",
  },
  osmre1: {
    title: "Blaster training, Module 1: Explosive Materials",
    by: "U.S. Office of Surface Mining Reclamation and Enforcement",
    url: "https://www.osmre.gov/sites/default/files/inline-files/Module1.pdf",
    read: "2026-12-22",
    sha: "b9d1b19cdb941608",
  },
  donovan: {
    title: "Fracture Toughness Based Models for the Prediction of Power Consumption, Product Size, and Capacity of Jaw Crushers, dissertation, July 2003",
    by: "James G. Donovan, Virginia Tech",
    url: "https://vtechworks.lib.vt.edu/handle/10919/28544",
    read: "2026-12-22",
    sha: "4482cab7a2c23356",
  },
  telsmith: {
    title: "Vibrating Equipment, catalog",
    by: "Telsmith",
    url: "https://tilindia.in/assets/pdf/Vibrating-Equipment.pdf",
    read: "2026-12-22",
    sha: "357cb0af22c31fd5",
  },
  fabtec: {
    title: "Fab Tec Vibrating Grizzly Feeder",
    by: "Power Equipment Company",
    url: "https://power-equip.com/p/fab-tec-vibrating-grizzly-feeder/",
    read: "2026-12-22",
    sha: "608b83a6eb95012b",
  },
  sizing: {
    title: "Principles of Screening and Sizing",
    by: "George Schlemmer",
    url: "https://911metallurgist.com/wp-content/uploads/2016/01/Principles-of-Screening-and-Sizing.pdf",
    read: "2026-12-22",
    sha: "e07be8670b8e2762",
  },
  chart: {
    title: "Crusher Product Gradation Charts",
    by: "911 Metallurgist",
    url: "https://www.911metallurgist.com/blog/crusher-product-gradation-charts/",
    read: "2026-12-22",
    sha: "42de76e30f33f33a",
  },
  astec: {
    title: "Screen Capacity Calculation, Technical Paper T-JCI-201",
    by: "Larry Olsen and Bob Carnes, Astec",
    url: "https://www.911metallurgist.com/blog/wp-content/uploads/2016/07/Screen-Capacity.pdf",
    read: "2026-12-22",
    sha: "c7c55d7dfcb80a39",
  },
  meka: {
    title: "Belt Conveyor Capacity Calculation, from section 9 of the MEKA crushing and screening handbook",
    by: "MEKA",
    url: "https://www.mekaglobal.com/en/blog/belt-conveyor-capacity-calculation",
    read: "2026-12-22",
    sha: "49861d97a85300b7",
  },
} as const satisfies Record<string, Paper>;

export interface Fact {
  value: number;
  unit: string;
  /** Where in the paper it stands. For an estimate, how it was made. */
  where: string;
  paper?: keyof typeof PAPERS;
}
const from = (paper: keyof typeof PAPERS) => (value: number, unit: string, where: string): Fact => ({ value, unit, where, paper });
const ours = (value: number, unit: string, where: string): Fact => ({ value, unit, where });
const [cat, metso, brakes, osm] = [from("cat980"), from("metso"), from("fmvss121"), from("osm2003")];
const [x15, endurant, toyo] = [from("x15"), from("endurant"), from("toyo")];
/** Newton metres in a pound-foot, metres in an inch and a foot, newtons in a pound, and radians a second in a turn a minute. */
const [LBFT, INCH, FOOT, LBF, RPM] = [1.355818, 0.0254, 0.3048, 4.448222, Math.PI / 30];
const [gages, blaster] = [from("bulletin656"), from("osmre1")];
const [donovan, telsmith, fabtec, sizing, chart, meka, astec] = [from("donovan"), from("telsmith"), from("fabtec"), from("sizing"), from("chart"), from("meka"), from("astec")];
/** Speeds in each gear, printed in km/h. */
const gears = (way: string, ...kmh: number[]) => kmh.map((v, i) => cat(v / 3.6, "m/s", `${way} ${i + 1}, page 2: ${v} km/h`));

/** The wheel loader, with the standard linkage and a 5.4 m³ general purpose bucket with a bolt-on edge. */
export const LOADER_FACTS = {
  weight: cat(30344, "kg", "Operating weight, page 2"),
  power: cat(293e3, "W", "Net power at 1,700 rpm, ISO 9249, page 2"),
  flow: cat(449 / 60000, "m³/s", "Implement system, maximum pump output, page 3: 449 L/min"),
  pressure: cat(34.3e6, "Pa", "Implement system, maximum operating pressure, page 3"),
  base: cat(3.8, "m", "Dimension 10, wheelbase, page 4"),
  hitch: cat(1.9, "m", "Dimension 9, rear axle to hitch, page 4"),
  tail: cat(2.661, "m", "Dimension 8, rear axle to edge of counterweight, page 4"),
  axle: cat(0.899, "m", "Dimension 1, height to axle centerline, page 4"),
  tread: cat(2.44, "m", "Dimension 26, tread width, page 4"),
  wide: cat(3.26, "m", "Dimension 25, width over tires, loaded, page 4"),
  roll: cat(0.935, "m", "Roll radius of the L4 tires, page 2"),
  hood: cat(3.064, "m", "Dimension 2, height to top of hood, page 4"),
  exhaust: cat(3.764, "m", "Dimension 3, height to top of exhaust pipe, page 4"),
  cab: cat(3.829, "m", "Dimension 4, height to top of ROPS, page 4"),
  under: cat(0.456, "m", "Dimension 7, ground clearance, page 4"),
  carry: cat(0.632, "m", "Dimension 13, hinge pin height at carry height, page 4"),
  high: cat(4.554, "m", "Dimension 14, hinge pin height at maximum lift, page 4"),
  dumpAngle: cat(52, "°", "Dimension 18, dump angle at maximum lift, on stops, page 4"),
  rackHigh: cat(61, "°", "Dimension 19, rack back at maximum lift, page 4"),
  rackCarry: cat(48, "°", "Dimension 20, rack back at carry height, page 4"),
  rackGround: cat(40, "°", "Dimension 21, rack back at ground, page 4"),
  bucket: cat(5.4, "m³", "Rated capacity, page 9"),
  bucketWide: cat(3.447, "m", "Width, page 9"),
  forward: gears("Forward", 6.9, 13.3, 23.5, 39.5),
  reverse: gears("Reverse", 7.8, 15.2, 26.9, 39.5),
  // Straight and at full turn, on tires that do not give. The two together say where the weight is.
  tips: cat(24219, "kg", "Static tipping load, straight, rigid tire, page 9"),
  tipsTurned: cat(20965, "kg", "Static tipping load, articulated 40°, rigid tire, page 9"),
  // What a run has to come out at. Tires, valves and cylinders were set from the tipping load, the
  // breakout force and the three times, so those five show that the model holds together.
  tipsSoft: cat(22809, "kg", "Static tipping load, straight, with tire deflection, page 9"),
  tipsTurnedSoft: cat(19706, "kg", "Static tipping load, articulated 40°, with tire deflection, page 9"),
  breakout: cat(227e3, "N", "Breakout force, page 9, 102 mm behind the cutting edge"),
  long: cat(9.673, "m", "Dimension 12, overall length with the bucket level on the ground, page 9"),
  reachLevel: cat(2.966, "m", "Reach at level lift arm and bucket level, page 9, from the front of the tires"),
  reachHigh: cat(1.481, "m", "Dimension 17, reach at maximum lift and 45° discharge, page 9"),
  clear: cat(3.287, "m", "Dimension 16, dump clearance at maximum lift and 45° discharge, page 9"),
  tall: cat(6.435, "m", "Dimension B, overall height with bucket at maximum lift, page 9"),
  raise: cat(5.3, "s", "Raise from carry position with rated payload, page 3"),
  dump: cat(1.7, "s", "Dump at maximum raise, page 3"),
  lower: cat(3.1, "s", "Lower, empty, float down, page 3"),
  // What nobody publishes.
  armsMass: ours(2500, "kg", "Steel in the arms, bellcrank, link and half of the cylinders as drawn"),
  bucketMass: ours(2800, "kg", "Plate and edge of the bucket as drawn"),
  tire: ours(2e6, "N/m", "One tire, set so that tires that give cost the tipping load what page 9 says they do"),
  free: ours(0.95, "m", "Radius of a 29.5R25 L4 tire off the ground: its axle height and what it gives under the machine"),
  driveline: ours(0.7, "", "Share of net power at the wheels through a torque converter, gears and axles"),
  grip: ours(0.6, "", "Rubber on a firm quarry floor"),
  rolling: ours(0.03, "", "Rolling resistance on a firm quarry floor, as a share of weight"),
} as const;

/** The primary crusher: Nordberg C120. */
export const CRUSHER_FACTS = {
  power: metso(160e3, "W", "Maximum installed power, page 11"),
  speed: metso(230, "rpm", "Speed, page 11"),
  weight: metso(27990, "kg", "Basic crusher weight, page 11"),
  wide: metso(1.2, "m", "Nominal feed opening, width, page 11"),
  deep: metso(0.87, "m", "Nominal feed opening, depth, page 11"),
  largest: metso(0.7, "m", "Estimated maximum feed size, page 11"),
} as const;
/** Metric tons an hour of the C120 on feed that has not been scalped, by closed side setting in mm (page 14). */
export const C120_CAPACITY: [setting: number, least: number, most: number][] = [
  [70, 205, 277], [80, 237, 321], [90, 269, 365], [100, 303, 409], [125, 391, 529], [150, 484, 654], [175, 581, 800],
];

/** Granite from two Virginia quarries, Thornburg and Spotsylvania, crushed between plates at a jaw's speed. */
export const ROCK_FACTS = {
  density: donovan(2678, "kg/m³", "Thornburg granite, Table 3.6, page 80: 125.1 g in a disc 47.174 mm across and 26.728 mm thick"),
  /** Broken and heaped, with the air between the stones. */
  loose: donovan(1680, "kg/m³", "Crusher feed, Table 5.3, page 134: mean of two granites, 1691 and 1670"),
  /** Edge of the cube that holds as much rock as one of the discs. */
  edge: donovan(0.036, "m", "Table 3.6, page 80: both granites"),
  grip: donovan(0.339, "", "On hardened steel by tilt test, Table 3.3, page 71: mean of a coarse and a fine granite, 0.335 and 0.342"),
  work: donovan(909, "J/kg", "To crush a disc once, plates closing to 31.75 mm, Table 4.3, page 94: mean of 0.272 and 0.233 kWh/t"),
  /** What one closing of the plates leaves of the discs: sieve in mm, then the share of each granite that passes it. */
  split: ([
    [38.1, 1, 1], [25.4, 0.3908, 0.4035], [19.1, 0.277, 0.2438], [12.7, 0.1845, 0.1551], [6.35, 0.1058, 0.0993], [4.75, 0.0872, 0.085],
    [3.36, 0.0704, 0.0706], [2.36, 0.0593, 0.062], [1.7, 0.0504, 0.0548], [1.19, 0.0439, 0.049], [0.85, 0.0384, 0.0438], [0.595, 0.034, 0.0389],
    [0.425, 0.0301, 0.0337], [0.3, 0.0264, 0.028], [0.21, 0.0224, 0.0226], [0.15, 0.0171, 0.0162], [0.105, 0.0141, 0.0131], [0.075, 0.0099, 0.0085],
  ] as const).map(([mm, thornburg, spotsylvania]) => [mm / 1000, donovan((thornburg + spotsylvania) / 2, "", `Tables AIII.13 and AIII.11, pages 200 and 198: passing ${mm} mm`)] as const),
  // What nobody publishes.
  point: ours(8e6, "Pa", "Point-load strength: between tensile strength over 1.25 and compressive strength over 22 of the same granites, 10.3 and 5.8 MPa"),
  easier: ours(0.5, "", "Larger stones take less energy for each kilogram: Bond's law, by one over the square root of size"),
} as const;
/** What jaw crushers make at a 6 in closed side setting: from a sieve down to the next, in, and percent of the product. */
export const JAW_PRODUCT = (
  [[9, 8, 2], [8, 7, 7], [7, 6, 10], [6, 5, 12], [5, 4, 14], [4, 3.5, 8], [3.5, 3, 8], [3, 2.5, 8], [2.5, 2, 8], [2, 1.5, 6], [1.5, 0.75, 6], [0.75, 0.5, 3], [0.5, 0.25, 3], [0.25, 0, 3]] as const
).map(([over, under, part]) => [over, under, chart(part, "%", `Column for 6 in: passing ${over} in, held on ${under} in`)] as const);
export const FEEDER_FACTS = {
  weight: telsmith(4563, "kg", "42 in by 16 ft, page 4: 10,050 lb"),
  power: telsmith(30 * 745.7, "W", "42 in by 16 ft, page 4: 30 hp"),
  /** Slope of the pan in degrees, and how fast rock travels down it. */
  pace: ([[0, 40], [5, 65], [10, 120]] as const).map(([slope, fpm]) => [slope, telsmith((fpm * 0.3048) / 60, "m/s", `Page 4: ${fpm} ft/min at ${slope}°`)] as const),
  /** Slope of the pan in degrees, and short tons an hour. */
  rated: ([[0, 420], [2, 483], [4, 567], [6, 672], [8, 798], [10, 945]] as const).map(([slope, tph]) => [slope, fabtec(tph, "short tons/h", `42 in by 16 ft at ${slope}°`)] as const),
  stroke: sizing(0.0143, "m", "Vibrating feeders, page 25: 1/2 to 5/8 in"),
  speed: sizing(750, "rpm", "Vibrating feeders, page 25: 700 to 800 rpm"),
} as const;
export const SCREEN_FACTS = {
  weight: telsmith(4413, "kg", "5 by 16 ft, three decks, inclined, page 7: 9,730 lb with its base"),
  power: telsmith(30 * 745.7, "W", "5 by 16 ft, three decks, inclined, page 7: 30 hp"),
  throwAngle: telsmith(45, "°", "Line of the stroke to the deck, page 9: 30 to 60, 45 is typical"),
  stroke: sizing(0.0127, "m", "Inclined screens, coarsest top decks, page 24: 1/2 in"),
  speed: sizing(700, "rpm", "The same row of the table, page 24"),
  slope: [sizing(18, "°", "Least slope for inclined screens of 1/4 in stroke and up, page 24"), sizing(25, "°", "Most slope for them, page 24")],
  /** How fast a bed travels down a deck that falls 20 degrees and is shaken in a 1/2 in circle at 1,000 rpm, turning with the flow. */
  travel: astec((70 * 0.3048) / 60, "m/s", "Page 29: 70 ft/min"),
  /** What is left of that when it turns against the flow. */
  against: astec(0.85, "", "Page 29: reduced 15%"),
} as const;
/** Troughed belts on three equal rollers. */
export const BELT_FACTS = {
  trough: meka(35, "°", "Side rollers, reference geometry of Table 1"),
  heap: meka(20, "°", "Slope of moving rock from edge to crown, reference geometry of Table 1; 15 to 25 for quarried stone"),
  /** Bare belt beside a full load: this share of the width and this much more. */
  edge: [meka(0.055, "", "Figure 1: edge clearance 0.055 B + 23 mm"), meka(0.023, "m", "The same line")],
  /** Width of the belt in m, and how much a full level belt carries at 1 m/s. */
  carries: ([[750, 215], [900, 318], [1000, 398], [1050, 441], [1200, 585]] as const).map(([mm, v]) => [mm / 1000, meka(v / 3600, "m³/s", `Table 1: ${v} m³/h on ${mm} mm`)] as const),
  /** Width of the belt in m, and the largest stone it may carry among finer ones. */
  lump: ([[750, 300], [900, 325], [1000, 375], [1050, 375], [1200, 450]] as const).map(([mm, most]) => [mm / 1000, meka(most / 1000, "m", `Table 4, about 80% fine: ${most} mm on ${mm} mm`)] as const),
} as const;

/** The road truck: a day cab with a 500 hp engine, twelve gears and air brakes. */
export const TRUCK_FACTS = {
  /** Engine speed and full torque, read off the printed curve. */
  curve: ([[900, 1630], [950, 1850], [1400, 1850], [1500, 1790], [1600, 1680], [1700, 1540]] as const).map(
    ([n, t]) => [x15(n * RPM, "rad/s", `Torque curve, page 2: ${n} rpm`), x15(t * LBFT, "N·m", `Torque curve of the 500 hp rating, page 2: ${t} lb-ft`)] as const,
  ),
  ratios: [14.43, 11.05, 8.44, 6.46, 4.95, 3.79, 2.91, 2.23, 1.7, 1.3, 1, 0.77].map((v, i) => endurant(v, "", `Ratio of gear ${i + 1}, overdrive model, page 2`)),
  tireAcross: toyo(41.5 * INCH, "m", "11R22.5, overall diameter: 41.5 in"),
  tireLoaded: toyo(19.3 * INCH, "m", "11R22.5, loaded radius: 19.3 in"),
  tireTurns: toyo(501, "1/mile", "11R22.5, revolutions per mile"),
  tireLoad: toyo(6175 * LBF, "N", "11R22.5, most load on a single tire: 6,175 lb at 105 psi"),
  /** Chamber pressure in psi, and the least that a trailer's brakes must hold back there for each pound of the axle's rating. */
  retards: ([[20, 0.05], [30, 0.12], [40, 0.18], [50, 0.25], [60, 0.31], [70, 0.37], [80, 0.41]] as const).map(
    ([psi, share]) => [psi, brakes(share, "", `Table III: retardation force over axle rating at ${psi} psi`)] as const,
  ),
  fills: brakes(0.45, "s", "S5.3.3.1(a): longest a truck may take to 60 psi, from 100 in its tanks"),
  empties: brakes(0.55, "s", "S5.3.4.1(a): longest a truck may take from 95 psi to 5"),
  fillsTrailer: brakes(0.6, "s", "S5.3.3.1(a): the same for a trailer"),
  emptiesTrailer: brakes(1.2, "s", "S5.3.4.1(a): the same for a trailer"),
  // What a run is checked against.
  /** Speed, and the farthest a loaded tractor may run on to a stop from it, with a trailer that has no brakes. */
  stops: ([[30, 65], [35, 89], [40, 114], [45, 144], [50, 176], [55, 212], [60, 250]] as const).map(
    ([mph, ft]) => [brakes((mph * 5280 * FOOT) / 3600, "m/s", `Table II: ${mph} mph`), brakes(ft * FOOT, "m", `Table II, column 3: ${ft} ft from ${mph} mph`)] as const,
  ),
  // What nobody publishes.
  clutch: ours(1356, "N·m", "Torque while the clutch slips: the 1,000 lb-ft that Cummins prints for its 2024 X15"),
  axleRatio: ours(2.64, "", "A common rear axle behind an overdrive gearbox: 1,100 rpm at 65 mph"),
  efficiency: ours(0.93, "", "Share of the engine's torque that reaches the wheels"),
  engineInertia: ours(3.6, "kg·m²", "Crank, flywheel and clutch of a 15 liter engine"),
  change: ours(0.45, "s", "Time without drive in an automated change of gear"),
  brakes: ours(0.0105, "1/psi", "Push of a tractor's brakes for each psi past the touch, over its axle rating: enough to meet the rule with air as slow as the rule allows"),
  grip: ours(0.8, "", "Best grip of a truck tire on dry pavement"),
  rolling: ours(0.0065, "", "Rolling resistance of low-resistance truck tires"),
  dragArea: ours(6.2, "m²", "Drag area of a tractor and dump trailer"),
  springs: ours(3.3e5, "N/m", "Air springs of a drive axle"),
  single: ours(13, "kg·m²", "One steer wheel, tire and hub about its axle"),
  dual: ours(25, "kg·m²", "Two tires, two wheels and a drum about their axle"),
} as const;

/** What a shot sends out: `a` times the scaled distance to the power `-b`, as the Bureau of Mines fitted it. */
export const SHOT_FACTS = {
  groundA: osm(119, "in/s", "Table 3, Bureau of Mines line for all components, RI 8507. Distance in ft over the square root of lb"),
  groundB: osm(1.52, "", "Table 3, the same line"),
  airA: osm(0.146, "psi", "Table 4, Bureau of Mines line for highwalls, RI 8485. Distance in ft over the cube root of lb"),
  airB: osm(0.823, "", "Table 4, the same line"),
} as const;

/**
 * The ground under the shot. It is the ground at Weaver Quarry in Alden, Iowa, as Bulletin 656 describes and
 * recorded it: 6 ft of soil on flat limestone. Four numbers are set so that the twin's single holes match the
 * readings behind the quarry's four single holes; the rounds of 3, 7 and 15 holes are left to check it by.
 */
export const SHAKE_FACTS = {
  soil: gages(6 * FOOT, "m", "Appendix D, site 1: 30 ft of face under 6 ft of overburden"),
  rockPress: gages(4360, "m/s", "Figure 4.1: first arrivals on the eight upward traces from 220 to 853 ft, read off by us, lie on 14,300 ft/s"),
  soilShear: gages(183, "m/s", "Table C-1, tests 4, 9, 10 and 18: half the outward peaks came faster than 25 Hz, the pace at which 6 ft of soil this quick sways"),
  soilPress: gages(520, "m/s", "Table C-1, the same tests: half the upward peaks came faster than 71 Hz, the pace at which 6 ft of soil this quick bounces"),
  rockRatio: ours(1.9, "", "Speed of pressure waves over shear waves, the figure usually quoted for limestone"),
  rockDensity: ours(2650, "kg/m³", "Sound limestone"),
  soilDensity: ours(1800, "kg/m³", "Firm, moist soil"),
  soilDamping: ours(0.05, "", "Share of critical damping in the soil. The swings in Figure 4.1 die at this pace or a little faster"),
  rockLoss: ours(15, "1/s", "Set so that single holes fade with distance as tests 4, 9, 10 and 18 did"),
  push: ours(0.01233, "m³/kg", "Growth of the hole for each kilogram, thrown rock and all. Set so that single holes shake as hard as tests 4, 9, 10 and 18 did"),
  rise: ours(0.002, "s", "How quickly the hole grows. The readings do not tell 1 ms from 3"),
  holeWide: ours(4.5, "in", "A common quarry drill size, and the smallest that takes 120 lb under a full stem here"),
  density: blaster(0.85, "g/cm³", "Page 28: bulk ANFO, 0.82 to 0.95"),
  perFoot: blaster(0.3405 * 0.85 * 4.5 ** 2, "lb/ft", "Page 11: 0.3405 times density in g/cm³ times the square of the hole in inches"),
  burn: blaster(12250 * FOOT, "m/s", "Page 28: ANFO detonates at 10,000 to 14,500 ft/s; the middle"),
} as const;

/** A one-story frame house, as the Office of Surface Mining's 25 houses near coal mines moved. */
export const HOUSE_FACTS = {
  sway: osm(7.6, "Hz", "Table 8, page 43: wood-frame houses swaying as a whole, 3 to 13 Hz"),
  damping: osm(0.082, "", "Table 9, page 43: the same houses, share of critical damping"),
  wall: ours(3.1, "m", "Height of the drawn house's walls"),
  cracks: osm(300, "µε", "Page 30: plaster and wallboard open at 300 to 1,000 millionths"),
  harmless: osm(0.5, "in/s", "Page 3: no damage has been seen below this ground vibration"),
  /** What a run is checked against. */
  stretch: osm(12.5, "µε", "Table 11, page 44: average for one-story frame houses; the most was 39.4"),
} as const;
