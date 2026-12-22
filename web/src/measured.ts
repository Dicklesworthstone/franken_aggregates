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
  cat770: {
    title: "770G Off-Highway Truck, AEHQ7213-03, 2019",
    by: "Caterpillar",
    url: "https://www.zeppelin.cz/fileadmin/helios_files/JPG/ToM/OHT/770G/770G_AEHQ7213-03_Specalog_2019.pdf",
    read: "2026-12-22",
    sha: "1744f71e01c8bcdc",
  },
  bkt: {
    title: "Earthmax SR 47 tire, sizes and dimensions",
    by: "BKT",
    url: "https://www.bkt-tires.com/ww/us/earthmax-sr-47",
    read: "2026-12-22",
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
  energies: {
    title: "Energy Efficiency in Rock Blasting, 2017",
    by: "Sanchidrián, Segarra and López",
    url: "https://link.springer.com/chapter/10.1007/978-3-319-54199-0_6",
    read: "2026-12-22",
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
  multicopters: {
    title: "Wind Tunnel and Hover Performance Test Results for Multicopter UAS Vehicles, 2016",
    by: "Russell, Jung, Willink and Glasner, NASA Ames Research Center",
    url: "https://ntrs.nasa.gov/citations/20160007399",
    read: "2026-12-22",
    sha: "3aa12963cfb52f50",
  },
  phantom: {
    title: "Phantom 4 RTK user manual, v1.4",
    by: "DJI",
    url: "https://arf.berkeley.edu/files/attachments/equipment/Phantom_4_RTK_User_Manual_v1.4__EN.pdf",
    read: "2026-12-22",
    sha: "46baf9c7fbd54dcd",
  },
  dryden: {
    title: "Distributionally Robust Density Control with Wasserstein Ambiguity Sets, Appendix E: the Dryden model at low altitude",
    by: "Pilipovsky and Tsiotras",
    url: "https://arxiv.org/pdf/2403.12378",
    read: "2026-12-22",
    sha: "0f646aa5fdcc0c38",
  },
  muckpiles: {
    title: "The Influential Role of Powder Factor vs. Delay in Full-Scale Blasting, 2022",
    by: "Sanchidrián, Segarra, Ouchterlony and Gómez, Rock Mechanics and Rock Engineering 55",
    url: "https://link.springer.com/article/10.1007/s00603-022-02856-1",
    read: "2026-12-22",
  },
  fills: {
    title: "Bucket fill factors",
    by: "Caterpillar",
    url: "https://www.cat.com/en_US/articles/ci-articles/bucket-fill-factors.html",
    read: "2026-12-22",
  },
  cycles: {
    title: "Get more wheel loader productivity",
    by: "Caterpillar",
    url: "https://www.cat.com/en_US/articles/for-owners/how-to-calculate-cat-wheel-loader-productivity.html",
    read: "2026-12-22",
  },
  swell: {
    title: "Continuous Monitoring and Improvement of the Blasting Process in Open Pit Mines Using Unmanned Aerial Vehicle Techniques, 2020",
    by: "Bamford, Medinac and Esmaeili",
    url: "https://www.dynsyslab.org/wp-content/papercite-data/pdf/bamford-rs20.pdf",
    read: "2026-12-22",
    sha: "bb0e1e2056711681",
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
const [haul, bkt] = [from("cat770"), from("bkt")];
const [x15, endurant, toyo] = [from("x15"), from("endurant"), from("toyo")];
/** Newton metres in a pound-foot, metres in an inch and a foot, newtons in a pound, and radians a second in a turn a minute. */
const [LBFT, INCH, FOOT, LBF, RPM] = [1.355818, 0.0254, 0.3048, 4.448222, Math.PI / 30];
const [gages, blaster] = [from("bulletin656"), from("osmre1")];
const [tunnel, phantom, dryden] = [from("multicopters"), from("phantom"), from("dryden")];
const [muckpiles, fills, cycles, swell, energies] = [from("muckpiles"), from("fills"), from("cycles"), from("swell"), from("energies")];
const [donovan, telsmith, fabtec, sizing, chart, meka, astec] = [from("donovan"), from("telsmith"), from("fabtec"), from("sizing"), from("chart"), from("meka"), from("astec")];
/** Speeds in each gear, printed in km/h. */
const gears = (way: string, ...kmh: number[]) => kmh.map((v, i) => cat(v / 3.6, "m/s", `${way} ${i + 1}, page 2: ${v} km/h`));

/** The wheel loader, with the standard linkage and a 5.4 m³ general purpose bucket with a bolt-on edge. */
export const LOADER_FACTS = {
  /** Share of its rated heap that a bucket brings out of blasted rock. */
  fillLeast: fills(0.75, "", "Blasted rock, average blasted, 75 to 90%"),
  fillMost: fills(0.95, "", "Blasted rock, well blasted, 80 to 95%"),
  /** Load, tip, four changes of direction and the way between, for an operator who knows the work. */
  roundLeast: cycles(27, "s", "Step 2: 27 to 33 seconds for a basic cycle"),
  roundMost: cycles(33, "s", "Step 2: 27 to 33 seconds for a basic cycle"),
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

/** Broken rock at the face: blast B7 of twelve full-scale shots whose muckpiles were weighed over sieves. */
export const BLAST_FACTS = {
  middle: muckpiles(0.175, "m", "Blast B7, Table 7: sieve that half of the mass passes, 175.0 mm"),
  largest: muckpiles(1.83, "m", "Blast B7, Table 6: largest piece, 1,830 mm"),
  shape: muckpiles(2.943, "", "Blast B7, Table 7: exponent of the Swebrec curve"),
  bench: muckpiles(12.2, "m", "Blast B7, Table 1: bench height"),
  sieved: muckpiles(1818500, "kg", "Blast B7, Table 2: mass that was sampled, of 3,554,105 kg shot"),
  density: ours(2680, "kg/m³", "Granite and similar rock"),
  /** A muckpile over the rock it was, hollows and all, before anybody dug it. */
  swell: swell(1.49, "", "Section 5.4, page 22: a 12 m bench surveyed by drone before and after its blast, 42,200 m³ of rock and 63,100 m³ of muckpile"),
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
/** The rigid truck that brings the rock, with its dual slope body. All of page 28 is marked approximate. */
export const HAULER_FACTS = {
  payload: haul(38200, "kg", "Target payload, 42.1 short tons, page 1"),
  struck: haul(17.6, "m³", "Dual slope body, struck, page 25"),
  base: haul(3.96, "m", "Dimension 5, wheelbase, page 28"),
  long: haul(8.796, "m", "Dimension 4, overall length, page 28"),
  roof: haul(8.199, "m", "Dimension 2, overall body length, page 28"),
  bed: haul(5.635, "m", "Dimension 3, inside body length, page 28"),
  tail: haul(2.586, "m", "Dimension 6, rear axle to tail, page 28"),
  rail: haul(3.147, "m", "Dimension 9, loading height empty, page 28"),
  deep: haul(1.404, "m", "Dimension 10, inside body depth at most, page 28"),
  canopy: haul(4.114, "m", "Dimension 17, front canopy height, page 28"),
  cab: haul(3.857, "m", "Dimension 1, height to top of ROPS, page 28"),
  under: haul(0.518, "m", "Dimension 7, ground clearance, page 28"),
  axle: haul(0.548, "m", "Dimension 18, rear axle clearance, page 28"),
  outside: haul(3.931, "m", "Dimension 15, outside body width, page 28"),
  inside: haul(3.627, "m", "Dimension 16, inside body width, page 28"),
  mirrors: haul(4.78, "m", "Dimension 12, operating width, page 28"),
  front: haul(3.11, "m", "Dimension 13, between the centers of the front tires, page 28"),
  rear: haul(2.536, "m", "Dimension 19, between the centers of the rear pairs, page 28"),
  tires: haul(3.693, "m", "Dimension 20, over the rear tires, page 28"),
  most: haul(45, "°", "Body fully raised, drawing on page 28"),
  clear: haul(0.506, "m", "Dimension 8, dump clearance, page 28"),
  tire: bkt((74.2 * 0.0254) / 2, "m", "18.00R33: overall diameter 74.2 in"),
  loaded: bkt(34.1 * 0.0254, "m", "18.00R33: static loaded radius 34.1 in"),
  wide: bkt(20.1 * 0.0254, "m", "18.00R33: overall width 20.1 in"),
  held: ours(32, "°", "Our choice: with the floor 24° down, rock just slides on steel and the driver can feed a small hopper a little at a time"),
} as const;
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

/** The survey drone: a Phantom 4 RTK by its manual, on the rotors NASA measured on a Phantom 3 of the same layout. */
export const DRONE_FACTS = {
  mass: phantom(1.391, "kg", "Weight with battery and propellers, page 65: 1,391 g"),
  battery: phantom(0.468, "kg", "Net weight of the battery, page 67: 468 g"),
  across: phantom(0.35, "m", "Diagonal distance between motors, page 65"),
  rotor: tunnel(9.4 * INCH, "m", "Table 1: rotor diameter 9.4 in"),
  /** Drag of the bare craft over the pressure of the wind. */
  face: tunnel(0.21 * FOOT * FOOT, "m²", "Figure 30: 0.21 ft², at any pitch"),
  /** What it takes to turn one rotor over the lift it gives, both at 5,300 rpm. */
  reach: tunnel(0.0163, "m", "Figures 39 and 40, one rotor alone at 5,300 rpm: 32 W, thrust coefficient 0.015"),
  top: tunnel(8000 * RPM, "rad/s", "Table A3: its rotor was run at up to 8,000 rpm"),
  lean: phantom((25 * Math.PI) / 180, "rad", "Most it tilts in positioning mode, page 65: 25°"),
  climb: phantom(6, "m/s", "Fastest climb, page 65"),
  sink: phantom(3, "m/s", "Fastest descent, page 65"),
  turn: phantom((150 * Math.PI) / 180, "rad/s", "Fastest turn, page 65: 150°/s"),
  // The gusts, near the ground. Heights are in feet there.
  gustUp: dryden(0.1, "", "Equation E.2: strength of the gusts up and down, as a share of the wind 20 ft up"),
  gustNear: dryden(0.177, "", "Equations E.2 and E.3: how gusts grow along and across the wind near the ground, 0.177 + 0.000823 z"),
  gustRise: dryden(0.000823, "1/ft", "Equations E.2 and E.3: the same, for each foot of height"),
  // The camera.
  /** Metres of ground in one pixel for each metre between them, and the picture's size. */
  pixel: phantom(1 / 3650, "", "Ground sample distance, page 66: H/36.5 cm in a pixel"),
  wide: phantom(5472, "pixels", "Largest picture, page 67: 5,472 × 3,648"),
  high: phantom(3648, "pixels", "Largest picture, page 67: 5,472 × 3,648"),
  // What a run is checked against.
  /** Lift of the whole craft in still air over ρA(ΩR)², all four rotors at 5,300 rpm. */
  still: tunnel(0.014, "", "Figure 38: thrust coefficient of the whole craft in still air at 5,300 rpm, read off the chart"),
  /** Speed of the wind in the tunnel, and the rotor speeds and noses-down of the readings, in rpm and degrees. */
  wind: tunnel(6.189, "m/s", "Figures 19 and 20: q = 0.48 lb/ft², 20 ft/s"),
  speeds: [4200, 4800, 5300, 5800, 6400],
  noses: [40, 30, 20, 10, 5, 2, 0],
  /** Lift and drag there in pounds, a row for each rotor speed, taken from the lines of the printed charts. */
  lifts: [
    [1.24, 1.6, 1.98, 2.08, 2.19, 2.2, 2.23],
    [1.69, 2.15, 2.47, 2.68, 2.79, 2.84, 2.86],
    [2.2, 2.66, 3.05, 3.31, 3.44, 3.47, 3.44],
    [2.63, 3.21, 3.68, 3.98, 4.04, 4.09, 4.12],
    [3.3, 3.97, 4.52, 4.81, 4.89, 4.99, 5.02],
  ],
  drags: [
    [-0.72, -0.57, -0.33, -0.01, 0.17, 0.29, 0.37],
    [-1.05, -0.83, -0.46, -0.06, 0.18, 0.32, 0.43],
    [-1.45, -1.08, -0.63, -0.12, 0.17, 0.35, 0.48],
    [-1.79, -1.34, -0.79, -0.14, 0.18, 0.4, 0.55],
    [-2.28, -1.72, -1.03, -0.21, 0.19, 0.42, 0.61],
  ],
  fastest: phantom(50 / 3.6, "m/s", "Top speed in positioning mode, page 65: 50 km/h"),
  // What nobody publishes.
  grab: ours(0.1144, "", "Lift of the blades for each unit of angle. This and the blade angle are the pair that comes nearest to six readings at once, each counted alike: still air in Figure 38 and the five lifts at 0° in Figure 19"),
  angle: ours(0.2152, "rad", "Blade angle at the tip, with the lift its curve adds. Fitted together with the figure above"),
  uneven: ours(1.15, "", "Draught through a real rotor over that of an ideal one, the usual allowance"),
  lag: ours(1.22, "", "Backward pull for each newton of lift and unit of forward speed over tip speed: fits the five drags at 0° of Figure 20"),
  cant: ours((3.1 * Math.PI) / 180, "rad", "Lean of each motor about its arm, scaled from the front and side views on page 9 of the manual"),
  every: ours(2.5, "s", "Between pictures, as long as such a camera needs to save one"),
} as const;

/** What a shot sends out: `a` times the scaled distance to the power `-b`, as the Bureau of Mines fitted it. */
export const SHOT_FACTS = {
  /** Share of the explosive's energy that ends up in the flying rock, and what the twin gives it. */
  thrownLeast: energies(0.03, "", "Abstract: least of ten quarry blasts, 3 to 21%"),
  thrownMost: energies(0.21, "", "Abstract: most of ten quarry blasts, 3 to 21%"),
  thrown: ours(0.12, "", "Share of the explosive’s energy that throws the rock: the middle of the measured range"),
  heat: ours(3.8e6, "J/kg", "Energy in a kilogram of ANFO, the figure usually quoted"),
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
