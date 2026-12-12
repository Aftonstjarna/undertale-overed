use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Mutex};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

pub const SOUNDTRACK_BACKUP_DIR: &str = "soundtrack.vanilla.bak";
pub const SOUNDTRACK_META_FILE: &str = "soundtrack-meta.json";
const SAMPLE_RATE: u32 = 44_100;
const CHANNELS: usize = 2;
const CROSSFADE_SEC: f64 = 0.01;
pub const DEFAULT_VORBIS_QUALITY: u8 = 9;

#[derive(Debug, Clone, Copy)]
pub enum SpliceOp {
    CopyStock {
        src_sec: f64,
        dst_sec: f64,
        len_sec: f64,
    },
    CopySelf {
        src_sec: f64,
        dst_sec: f64,
        len_sec: f64,
    },
    CopyStockResampled {
        src_sec: f64,
        dst_sec: f64,
        len_sec: f64,
    },
    RotateRight {
        start_sec: f64,
        shift_sec: f64,
        len_sec: f64,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct TrackRecipe {
    pub game_stem: &'static str,
    pub ost_track: u16,
    pub speed_pct: f64,
    pub gain_db: f64,
    pub start_sec: f64,
    pub len_sec: f64,
    pub splices: &'static [SpliceOp],
}

impl TrackRecipe {
    const fn simple(
        game_stem: &'static str,
        ost_track: u16,
        speed_pct: f64,
        gain_db: f64,
        start_sec: f64,
        len_sec: f64,
    ) -> Self {
        Self {
            game_stem,
            ost_track,
            speed_pct,
            gain_db,
            start_sec,
            len_sec,
            splices: &[],
        }
    }

    const fn with_splices(
        game_stem: &'static str,
        ost_track: u16,
        speed_pct: f64,
        gain_db: f64,
        start_sec: f64,
        len_sec: f64,
        splices: &'static [SpliceOp],
    ) -> Self {
        Self {
            game_stem,
            ost_track,
            speed_pct,
            gain_db,
            start_sec,
            len_sec,
            splices,
        }
    }

    pub fn out_filename(&self) -> String {
        format!("mus_{}.ogg", self.game_stem)
    }
}

/// Canonical 1..101 OST track titles (used to match untagged/reordered rips by title).
const OST_TITLES: [(u16, &str); 101] = [
    (1, "Once Upon a Time"),
    (2, "Start Menu"),
    (3, "Your Best Friend"),
    (4, "Fallen Down"),
    (5, "Ruins"),
    (6, "Uwa!! So Temperate"),
    (7, "Anticipation"),
    (8, "Unnecessary Tension"),
    (9, "Enemy Approaching"),
    (10, "Ghost Fight"),
    (11, "Determination"),
    (12, "Home"),
    (13, "Home (Music Box)"),
    (14, "Heartache"),
    (15, "sans."),
    (16, "Nyeh Heh Heh!"),
    (17, "Snowy"),
    (18, "Uwa!! So Holiday"),
    (19, "Dogbass"),
    (20, "Mysterious Place"),
    (21, "Dogsong"),
    (22, "Snowdin Town"),
    (23, "Shop"),
    (24, "Bonetrousle"),
    (25, "Dating Start!"),
    (26, "Dating Tense!"),
    (27, "Dating Fight!"),
    (28, "Premonition"),
    (29, "Danger Mystery"),
    (30, "Undyne"),
    (31, "Waterfall"),
    (32, "Run!"),
    (33, "Quiet Water"),
    (34, "Memory"),
    (35, "Bird That Carries You Over A Disproportionately Small Gap"),
    (36, "Dummy!"),
    (37, "Pathetic House"),
    (38, "Spooktune"),
    (39, "Spookwave"),
    (40, "Ghouliday"),
    (41, "Chill"),
    (42, "Thundersnail"),
    (43, "Temmie Village"),
    (44, "Tem Shop"),
    (45, "NGAHHH!!"),
    (46, "Spear of Justice"),
    (47, "Ooo"),
    (48, "Alphys"),
    (49, "It's Showtime!"),
    (50, "Metal Crusher"),
    (51, "Another Medium"),
    (52, "Uwa!! So HEATS!!"),
    (53, "Stronger Monsters"),
    (54, "Hotel"),
    (
        55,
        "Can You Really Call This A Hotel, I Didn't Receive A Mint On My Pillow Or Anything",
    ),
    (56, "Confession"),
    (57, "Live Report"),
    (58, "Death Report"),
    (59, "Spider Dance"),
    (60, "Wrong Enemy !?"),
    (61, "Oh! One True Love"),
    (62, "Oh! Dungeon"),
    (63, "It's Raining Somewhere Else"),
    (64, "CORE Approach"),
    (65, "CORE"),
    (66, "Last Episode!"),
    (67, "Oh My..."),
    (68, "Death By Glamour"),
    (69, "For The Fans"),
    (70, "Long Elevator"),
    (71, "Undertale"),
    (72, "Song That Might Play When You Fight Sans"),
    (73, "The Choice"),
    (74, "Small Shock"),
    (75, "Barrier"),
    (76, "Bergentrückung"),
    (77, "ASGORE"),
    (78, "You Idiot"),
    (79, "Your Best Nightmare"),
    (80, "Finale"),
    (81, "An Ending"),
    (82, "She's Playing Piano"),
    (83, "Here We Are"),
    (84, "Amalgam"),
    (85, "Fallen Down (Reprise)"),
    (86, "Don't Give Up"),
    (87, "Hopes And Dreams"),
    (88, "Burn In Despair!"),
    (89, "SAVE The World"),
    (90, "His Theme"),
    (91, "Final Power"),
    (92, "Reunited"),
    (93, "Menu (Full)"),
    (94, "Respite"),
    (95, "Bring It In, Guys!"),
    (96, "Last Goodbye"),
    (97, "But The Earth Refused To Die"),
    (98, "Battle Against A True Hero"),
    (99, "Power Of \"NEO\""),
    (100, "MEGALOVANIA"),
    (101, "Good Night"),
];

// Mapping parameters adapted from SoBiT's FlacMyGame (https://github.com/sobitcorp/FlacMyGame).
static OST_RECIPES: &[TrackRecipe] = &[
    TrackRecipe::with_splices(
        "story",
        1,
        89.5,
        -2.4,
        0.0,
        0.0,
        &[
            SpliceOp::RotateRight {
                start_sec: 13.0,
                shift_sec: 0.2,
                len_sec: 0.0,
            },
            SpliceOp::RotateRight {
                start_sec: 26.1,
                shift_sec: 0.27,
                len_sec: 0.0,
            },
        ],
    ),
    TrackRecipe::simple("menu0", 2, 100.0, 1.0, 0.0, 0.0),
    TrackRecipe::simple("flowey", 3, 100.0, -4.92, 0.0, 0.0),
    TrackRecipe::with_splices(
        "ruins",
        5,
        100.0,
        -0.75,
        0.005,
        91.302,
        &[SpliceOp::CopyStock {
            src_sec: 90.875,
            dst_sec: 90.87,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::simple("options_fall", 6, 100.0, 0.0, 0.0, 54.8721),
    TrackRecipe::simple("prebattle1", 7, 100.0, -0.03, 0.0, 10.4925),
    TrackRecipe::simple("tension", 8, 100.0, 0.0, 0.0, 6.508),
    TrackRecipe::simple("battle1", 9, 100.0, 0.0, 0.0, 55.08546),
    TrackRecipe::simple("ghostbattle", 10, 100.0, -1.8, 0.0, 51.2046),
    TrackRecipe::simple("gameover", 11, 92.529, -2.4, 0.0, 50.1),
    TrackRecipe::simple("house1", 12, 100.0, -2.0, 0.0, 0.0),
    TrackRecipe::simple("house2", 13, 100.0, 0.0, 0.0, 0.0),
    TrackRecipe::simple("boss1", 14, 100.0, 0.0, 0.0, 0.0),
    TrackRecipe::simple("muscle", 15, 100.0, -4.5, 0.0, 22.5058),
    TrackRecipe::simple("papyrus", 16, 100.0, -0.42, 0.0, 32.013),
    TrackRecipe::simple("snowy", 17, 100.0, -1.7, 0.0, 102.3028),
    TrackRecipe::simple("options_winter", 18, 100.0, -1.6, 0.0, 13.7143),
    TrackRecipe::simple("dogmeander", 19, 111.67, -1.6, 0.0, 0.0),
    TrackRecipe::simple("mystery", 20, 100.0, -3.5, 0.0, 42.9874),
    TrackRecipe::simple("dogsong", 21, 100.0, -1.3, 0.0, 36.3174),
    TrackRecipe::simple("town", 22, 100.0, -4.0, 0.0, 75.6259),
    TrackRecipe::simple("shop", 23, 100.0, -3.3, 0.0, 49.5528),
    TrackRecipe::simple("papyrusboss", 24, 100.0, -0.5, 0.0, 0.0),
    TrackRecipe::simple("date", 25, 100.0, -2.2, 0.0, 0.0),
    TrackRecipe::simple("date_tense", 26, 100.0, -3.4, 0.0, 25.6159),
    TrackRecipe::simple("date_fight", 27, 100.0, -1.4, 0.0, 34.3074),
    TrackRecipe::simple("mysteriousroom2", 28, 57.5, -2.5, 0.0, 29.0664),
    TrackRecipe::with_splices(
        "undynescary",
        29,
        100.0,
        -1.2,
        0.0003,
        13.736,
        &[SpliceOp::CopyStock {
            src_sec: 0.0,
            dst_sec: 0.0,
            len_sec: 3.4982,
        }],
    ),
    TrackRecipe::simple("undynetheme", 30, 100.0, 0.0, 0.003, 37.564),
    TrackRecipe::simple("waterfall", 31, 100.0, 0.0, 0.0, 123.4996),
    TrackRecipe::simple("undynefast", 32, 100.0, -1.15, 0.0, 23.04),
    TrackRecipe::simple("waterquiet", 33, 88.96, 0.0, 0.0, 30.022),
    TrackRecipe::simple("musicbox", 34, 100.0, -3.4, 0.0, 72.0123),
    TrackRecipe::with_splices(
        "birdsong",
        35,
        100.0,
        -2.6,
        0.0,
        0.0,
        &[
            SpliceOp::CopyStock {
                src_sec: 19.4117,
                dst_sec: 19.4117,
                len_sec: 0.0,
            },
            SpliceOp::CopyStock {
                src_sec: 0.0,
                dst_sec: 0.0,
                len_sec: 0.02,
            },
        ],
    ),
    TrackRecipe::simple("dummybattle", 36, 100.0, -1.42, 0.0, 0.0),
    TrackRecipe::simple("napstahouse", 37, 100.0, -3.5, 0.0, 0.0),
    TrackRecipe::simple("spoopy", 38, 100.0, -4.0, 0.0, 0.0),
    TrackRecipe::simple("spoopy_wave", 39, 100.0, -4.7, 0.0, 23.6234),
    TrackRecipe::simple("spoopy_holiday", 40, 100.0, -8.5, 0.0, 11.5896),
    TrackRecipe::simple("race", 42, 100.0, -3.0, 0.0, 41.6174),
    TrackRecipe::simple("temvillage", 43, 100.0, -2.1, 0.0, 57.1458),
    TrackRecipe::simple("temshop", 44, 100.0, -2.2, 0.0, 40.2094),
    TrackRecipe::simple("undynetruetheme", 45, 100.0, 0.0, 0.0, 80.64),
    TrackRecipe::simple("undyneboss", 46, 100.0, 0.2, 0.0, 113.613),
    TrackRecipe::simple("lab", 48, 100.0, -1.1, 0.0, 84.4408),
    TrackRecipe::simple("mtgameshow", 49, 100.0, -1.0, 0.0, 45.18),
    TrackRecipe::simple("mettatonbattle", 50, 100.0, -2.6, 0.0, 62.0858),
    TrackRecipe::simple("anothermedium", 51, 100.0, -0.6, 0.0, 0.0),
    TrackRecipe::simple("options_summer", 52, 100.0, 0.0, 0.0, 0.0),
    TrackRecipe::simple("battle2", 53, 100.0, -0.4, 0.0, 61.7157),
    TrackRecipe::simple("hotel", 54, 100.0, -0.4, 0.0, 82.5832),
    TrackRecipe::simple("hotel_battle", 55, 100.0, -0.05, 0.0, 60.4746),
    TrackRecipe::simple("confession", 56, 100.0, 0.0, 0.0, 19.7954),
    TrackRecipe::simple("news", 57, 100.0, -1.8, 0.0, 15.656),
    TrackRecipe::simple("news_battle", 58, 100.0, -0.4, 0.0, 45.3408),
    TrackRecipe::simple("spider", 59, 100.0, 0.2, 0.0, 100.1756),
    TrackRecipe::simple("wrongworld", 60, 100.0, 0.8, 0.0, 57.8873),
    TrackRecipe::with_splices(
        "mettmusical1",
        61,
        100.0,
        -3.2,
        0.0,
        18.014,
        &[SpliceOp::CopyStock {
            src_sec: 15.99,
            dst_sec: 15.99,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::with_splices(
        "mettmusical2",
        61,
        100.0,
        -3.1,
        15.999,
        18.014,
        &[SpliceOp::CopyStock {
            src_sec: 15.9913,
            dst_sec: 15.992,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::with_splices(
        "mettmusical3",
        61,
        100.0,
        -3.0,
        48.0019,
        18.014,
        &[SpliceOp::CopyStock {
            src_sec: 16.006,
            dst_sec: 16.006,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::simple("mettmusical4", 61, 100.0, -3.0, 64.0019, 0.0),
    TrackRecipe::simple("operatile", 62, 100.0, -1.8, 0.0, 0.0),
    TrackRecipe::with_splices(
        "sansdate",
        63,
        100.0,
        0.22,
        0.0,
        170.0,
        &[SpliceOp::CopyStock {
            src_sec: 160.806,
            dst_sec: 160.806,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::with_splices(
        "coretransition",
        64,
        100.0,
        -0.6,
        0.0,
        11.86648,
        &[
            SpliceOp::CopyStock {
                src_sec: 0.0001,
                dst_sec: 0.0,
                len_sec: 2.8068,
            },
            SpliceOp::CopyStock {
                src_sec: 9.5428,
                dst_sec: 9.5427,
                len_sec: 0.0,
            },
        ],
    ),
    TrackRecipe::simple("core", 65, 100.0, -0.8, 0.0, 164.5884),
    TrackRecipe::simple("mettafly", 66, 100.0, 0.0, 0.0, 0.0),
    TrackRecipe::simple("mettaton_pretransform", 67, 100.0, 0.4, 0.0, 0.0),
    TrackRecipe::simple("mettaton_ex", 68, 100.0, -0.8, 0.0, 132.9772),
    TrackRecipe::simple("mettsad", 69, 100.0, -1.1, 0.0, 104.6928),
    TrackRecipe::simple("elevator_last", 70, 100.0, 0.0, 0.0, 18.8706),
    TrackRecipe::with_splices(
        "endarea_parta",
        71,
        84.9414,
        0.1,
        0.0,
        211.924,
        &[
            SpliceOp::CopySelf {
                src_sec: 126.0344,
                dst_sec: 142.0385,
                len_sec: 5.0,
            },
            SpliceOp::CopySelf {
                src_sec: 112.0309,
                dst_sec: 144.0391,
                len_sec: 40.0,
            },
            SpliceOp::CopyStockResampled {
                src_sec: 174.0026,
                dst_sec: 174.04675,
                len_sec: 0.0,
            },
        ],
    ),
    TrackRecipe::with_splices(
        "endarea_partb",
        71,
        84.9414,
        0.2,
        169.5727,
        0.0,
        &[SpliceOp::CopyStockResampled {
            src_sec: 0.0,
            dst_sec: 0.0,
            len_sec: 3.015,
        }],
    ),
    TrackRecipe::simple("chokedup", 73, 100.0, -0.3, 0.0, 131.2086),
    TrackRecipe::simple("smallshock", 74, 100.0, -2.0, 0.0, 0.0),
    TrackRecipe::simple("barrier", 75, 100.0, 3.1, 0.0, 28.34),
    TrackRecipe::simple("bergentruckung", 76, 100.0, 1.25, 0.0, 17.385),
    TrackRecipe::simple("vsasgore", 77, 100.0, -0.3, 0.0, 154.639),
    TrackRecipe::simple("yourbestfriend_3", 78, 100.0, 1.1, 0.0, 29.1615),
    TrackRecipe::simple("repeat_1", 79, 100.0, -1.8, 149.05674, 5.0515),
    TrackRecipe::with_splices(
        "repeat_2",
        79,
        100.0,
        -1.8,
        154.10825,
        5.0548,
        &[SpliceOp::CopySelf {
            src_sec: 3.78766,
            dst_sec: 0.0,
            len_sec: 0.2,
        }],
    ),
    TrackRecipe::simple("f_intro", 79, 100.0, -1.8, 0.0, 16.2902),
    TrackRecipe::with_splices(
        "f_part1",
        79,
        100.0,
        -1.8,
        22.7388,
        30.31655,
        &[SpliceOp::CopyStock {
            src_sec: 25.2629,
            dst_sec: 25.2629,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::with_splices(
        "f_part2",
        79,
        100.0,
        -1.8,
        87.1618,
        27.79138,
        &[SpliceOp::CopyStock {
            src_sec: 22.7347,
            dst_sec: 22.7347,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::with_splices(
        "f_part3",
        79,
        100.0,
        -2.0,
        149.08344,
        25.27346,
        &[
            SpliceOp::CopyStock {
                src_sec: 0.0,
                dst_sec: 0.0,
                len_sec: 20.4435,
            },
            SpliceOp::CopySelf {
                src_sec: 25.18,
                dst_sec: 25.23,
                len_sec: 0.05,
            },
        ],
    ),
    TrackRecipe::simple("f_6s_1", 79, 100.0, -1.9, 54.3177, 15.1567),
    TrackRecipe::with_splices(
        "f_6s_2",
        79,
        100.0,
        -1.9,
        70.7384,
        30.3164,
        &[
            SpliceOp::CopySelf {
                src_sec: 0.0,
                dst_sec: 15.1582,
                len_sec: 0.0,
            },
            SpliceOp::CopyStock {
                src_sec: 15.1578,
                dst_sec: 15.1578,
                len_sec: 0.4719,
            },
        ],
    ),
    TrackRecipe::simple("f_6s_3", 79, 100.0, -1.9, 116.2155, 15.154),
    TrackRecipe::with_splices(
        "f_6s_4",
        79,
        100.0,
        -1.9,
        132.63358,
        30.3158,
        &[
            SpliceOp::CopySelf {
                src_sec: 0.0,
                dst_sec: 15.1579,
                len_sec: 0.0,
            },
            SpliceOp::CopyStock {
                src_sec: 15.1565,
                dst_sec: 15.1565,
                len_sec: 0.473,
            },
        ],
    ),
    TrackRecipe::with_splices(
        "f_6s_5",
        79,
        100.0,
        -1.9,
        175.58165,
        30.3146,
        &[
            SpliceOp::CopySelf {
                src_sec: 0.0,
                dst_sec: 15.1573,
                len_sec: 0.0,
            },
            SpliceOp::CopyStock {
                src_sec: 15.0028,
                dst_sec: 15.0028,
                len_sec: 0.4676,
            },
        ],
    ),
    TrackRecipe::simple("f_6s_6", 79, 100.0, -1.9, 192.002, 15.1578),
    TrackRecipe::with_splices(
        "f_finale_1_l",
        80,
        100.0,
        0.1,
        0.0,
        21.4788,
        &[SpliceOp::CopyStock {
            src_sec: 20.2032,
            dst_sec: 20.19927,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::with_splices(
        "f_finale_2",
        80,
        100.0,
        0.0,
        20.21052,
        41.7076,
        &[SpliceOp::CopyStock {
            src_sec: 40.41818,
            dst_sec: 40.41845,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::with_splices(
        "f_finale_3",
        80,
        100.0,
        0.0,
        60.63158,
        60.6331,
        &[SpliceOp::CopySelf {
            src_sec: 0.00206,
            dst_sec: 40.4231,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::simple("z_ending", 81, 100.0, -3.0, 0.0, 0.0),
    TrackRecipe::simple("endingexcerpt1", 81, 100.0, -3.0, 61.202, 28.8095),
    TrackRecipe::simple("endingexcerpt2", 81, 100.0, -3.0, 90.0115, 57.59945),
    TrackRecipe::simple("undynepiano", 82, 100.0, -1.8, 0.0, 8.6365),
    TrackRecipe::simple("hereweare", 83, 100.0, 1.2, 0.0, 124.9597),
    TrackRecipe::simple("amalgam", 84, 100.0, -1.2, 0.0, 0.0),
    TrackRecipe::simple("fallendown2", 85, 100.0, -0.3, 0.0, 0.0),
    TrackRecipe::with_splices(
        "dontgiveup",
        86,
        100.0,
        0.0,
        0.0,
        120.0095,
        &[SpliceOp::CopySelf {
            src_sec: 87.0092,
            dst_sec: 111.00908,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::simple("xpart", 87, 94.8219, 0.0, 0.0, 180.0034),
    TrackRecipe::simple("a2", 88, 100.0, 0.0, 0.0, 14.2261),
    TrackRecipe::simple("xpart_2", 89, 100.0, 0.0, 0.002, 106.675),
    TrackRecipe::with_splices(
        "xpart_a",
        90,
        100.0,
        0.0,
        0.0,
        69.3371,
        &[SpliceOp::CopyStock {
            src_sec: 63.9319,
            dst_sec: 63.9299,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::simple("xpart_b", 90, 100.0, 0.0, 63.9997, 42.6719),
    TrackRecipe::simple("xpart_back", 91, 100.0, 1.0, 0.0, 17.208),
    TrackRecipe::simple("reunited", 92, 100.0, 0.25, 0.0, 282.48),
    TrackRecipe::simple("menu6", 93, 100.0, 2.4, 0.0, 0.0),
    TrackRecipe::simple("cast_1", 95, 100.0, 0.0, 0.0, 35.65957),
    TrackRecipe::with_splices(
        "cast_2",
        95,
        100.0,
        0.0,
        35.65678,
        19.20067,
        &[SpliceOp::CopyStock {
            src_sec: 0.0,
            dst_sec: 0.0,
            len_sec: 0.51886,
        }],
    ),
    TrackRecipe::simple("cast_3", 95, 100.0, 0.2, 54.85745, 35.6586),
    TrackRecipe::with_splices(
        "cast_4",
        95,
        100.0,
        0.1,
        90.5144,
        49.8808,
        &[SpliceOp::CopyStock {
            src_sec: 45.1575,
            dst_sec: 45.1575,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::simple("cast_5", 95, 100.0, 0.1, 135.6773, 71.2867),
    TrackRecipe::with_splices(
        "cast_6",
        95,
        100.0,
        0.0,
        207.399,
        21.8195,
        &[SpliceOp::CopyStock {
            src_sec: 20.3965,
            dst_sec: 20.3965,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::simple("cast_7", 95, 100.0, 3.3, 227.8059, 21.23496),
    TrackRecipe::simple("express_myself", 96, 100.0, 0.0, 0.0, 0.0),
    TrackRecipe::with_splices(
        "x_undyne_pre",
        97,
        100.0,
        -0.5,
        1.0,
        13.71438,
        &[SpliceOp::RotateRight {
            start_sec: 0.0,
            shift_sec: 0.88976,
            len_sec: 0.0,
        }],
    ),
    TrackRecipe::simple("x_undyne", 98, 100.0, 0.2, 0.0, 153.6),
    TrackRecipe::simple("mettaton_neo", 99, 100.0, 0.0, 0.0, 26.49012),
    TrackRecipe::simple("zz_megalovania", 100, 100.0, 0.0, 0.0, 0.0),
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SoundtrackMeta {
    pub album_name: String,
    pub replaced_count: usize,
    pub has_mewmew: bool,
    pub extra_files: Vec<String>,
    pub backed_up_files: Vec<String>,
}

#[derive(Debug, Clone)]
pub enum TrackJobKind {
    OstRecipe(usize),
    DirectExtra,
}

#[derive(Debug, Clone)]
pub struct TrackJob {
    pub out_filename: String,
    pub source_path: PathBuf,
    pub kind: TrackJobKind,
}

#[derive(Debug, Clone)]
pub struct SoundtrackPlan {
    pub album_name: String,
    pub audio_files_scanned: usize,
    pub matched_game_tracks: usize,
    pub has_mewmew: bool,
    pub missing_ost_tracks: Vec<u16>,
    pub jobs: Vec<TrackJob>,
}

#[derive(Debug, Clone, Default)]
struct AudioTags {
    track_num: Option<u16>,
    title: Option<String>,
}

fn is_supported_audio_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if name.starts_with('.') {
        return false;
    }
    let Ok(meta) = path.metadata() else {
        return false;
    };
    if !meta.is_file() || meta.len() < 128 {
        return false;
    }
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "flac" | "wav" | "ogg" | "mp3" | "m4a" | "opus"
    )
}

fn format_priority(path: &Path) -> u8 {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("flac") => 4,
        Some("wav") => 3,
        Some("ogg") | Some("opus") => 2,
        Some("mp3") | Some("m4a") => 1,
        _ => 0,
    }
}

fn normalize_title(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' | 'Á' | 'À' | 'Ä' | 'Â' | 'Ã' | 'Å' => {
                Some('a')
            }
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => Some('e'),
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => Some('i'),
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => Some('o'),
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => Some('u'),
            'ñ' | 'Ñ' => Some('n'),
            c if c.is_ascii_alphanumeric() => Some(c.to_ascii_lowercase()),
            _ => None,
        };
        if let Some(c) = mapped {
            out.push(c);
        }
    }
    out
}

fn parse_track_number(val: &str) -> Option<u16> {
    let digits: String = val
        .trim()
        .split('/')
        .next()
        .unwrap_or("")
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u16>().ok()
    }
}

/// Reads `TRACKNUMBER` and `TITLE` from a FLAC `VORBIS_COMMENT` metadata block.
fn read_flac_vorbis_comments(path: &Path) -> Option<AudioTags> {
    if !path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("flac"))
    {
        return None;
    }

    let mut file = File::open(path).ok()?;
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic).ok()?;

    // Skip optional ID3v2 header prepended before fLaC.
    if &magic[..3] == b"ID3" {
        let mut rest = [0u8; 6];
        file.read_exact(&mut rest).ok()?;
        let size = ((rest[2] as u64 & 0x7F) << 21)
            | ((rest[3] as u64 & 0x7F) << 14)
            | ((rest[4] as u64 & 0x7F) << 7)
            | (rest[5] as u64 & 0x7F);
        file.seek(SeekFrom::Start(10 + size)).ok()?;
        file.read_exact(&mut magic).ok()?;
    }

    if &magic != b"fLaC" {
        return None;
    }

    let mut tags = AudioTags::default();
    loop {
        let mut hdr = [0u8; 4];
        if file.read_exact(&mut hdr).is_err() {
            break;
        }
        let is_last = (hdr[0] & 0x80) != 0;
        let block_type = hdr[0] & 0x7F;
        let block_len = ((hdr[1] as usize) << 16) | ((hdr[2] as usize) << 8) | (hdr[3] as usize);
        if block_len > 16 * 1024 * 1024 {
            break;
        }

        if block_type == 4 {
            let mut buf = vec![0u8; block_len];
            file.read_exact(&mut buf).ok()?;
            let mut pos = 0usize;
            if buf.len() < 4 {
                break;
            }
            let vendor_len = u32::from_le_bytes(buf[pos..pos + 4].try_into().ok()?) as usize;
            pos = pos.saturating_add(4).saturating_add(vendor_len);
            if pos + 4 > buf.len() {
                break;
            }
            let comment_count = u32::from_le_bytes(buf[pos..pos + 4].try_into().ok()?) as usize;
            pos += 4;
            for _ in 0..comment_count.min(4096) {
                if pos + 4 > buf.len() {
                    break;
                }
                let item_len = u32::from_le_bytes(buf[pos..pos + 4].try_into().ok()?) as usize;
                pos += 4;
                if pos + item_len > buf.len() {
                    break;
                }
                if let Ok(entry) = std::str::from_utf8(&buf[pos..pos + item_len]) {
                    if let Some((k, v)) = entry.split_once('=') {
                        if k.eq_ignore_ascii_case("TRACKNUMBER") {
                            if let Some(n) = parse_track_number(v) {
                                tags.track_num = Some(n);
                            }
                        } else if k.eq_ignore_ascii_case("TITLE") {
                            let trimmed = v.trim();
                            if !trimmed.is_empty() {
                                tags.title = Some(trimmed.to_string());
                            }
                        }
                    }
                }
                pos += item_len;
            }
            return Some(tags);
        } else {
            file.seek(SeekFrom::Current(block_len as i64)).ok()?;
        }

        if is_last {
            break;
        }
    }

    Some(tags)
}

fn title_candidates_from_filename(stem: &str) -> (Vec<String>, Option<u16>) {
    let mut candidates = Vec::new();
    let mut trimmed = stem.trim();
    let mut lead_num = None;

    // Parse leading track numbers such as "01 Once Upon a Time" or "100 - MEGALOVANIA".
    let digit_len = trimmed
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .count();
    if (1..=3).contains(&digit_len) {
        let rest = trimmed[digit_len..].trim_start();
        if rest.is_empty()
            || rest.starts_with('-')
            || rest.starts_with('.')
            || rest.starts_with('_')
            || trimmed
                .as_bytes()
                .get(digit_len)
                .is_some_and(u8::is_ascii_whitespace)
        {
            if let Ok(n) = trimmed[..digit_len].parse::<u16>() {
                lead_num = Some(n);
            }
            trimmed = rest.trim_start_matches(['-', '.', '_', ' ']);
        }
    }

    if !trimmed.is_empty() {
        candidates.push(trimmed.to_string());
    }
    let mut split_rights = Vec::new();
    if let Some((_, after_artist)) = trimmed.split_once(" - ") {
        split_rights.push(after_artist.trim());
    }
    if let Some((_, after_last)) = trimmed.rsplit_once(" - ") {
        if !split_rights.contains(&after_last.trim()) {
            split_rights.push(after_last.trim());
        }
    }
    for right in split_rights {
        let right_digits = right.chars().take_while(|c| c.is_ascii_digit()).count();
        if lead_num.is_none() && (1..=3).contains(&right_digits) {
            let after_num = right[right_digits..].trim_start();
            if after_num.is_empty()
                || after_num.starts_with('-')
                || after_num.starts_with('.')
                || right
                    .as_bytes()
                    .get(right_digits)
                    .is_some_and(u8::is_ascii_whitespace)
            {
                if let Ok(n) = right[..right_digits].parse::<u16>() {
                    lead_num = Some(n);
                }
                let bare = after_num.trim_start_matches(['-', '.', ' ']);
                if !bare.is_empty() {
                    candidates.push(bare.to_string());
                }
            }
        }
        if !right.is_empty() {
            candidates.push(right.to_string());
        }
    }

    (candidates, lead_num)
}

fn build_ost_title_map() -> HashMap<String, u16> {
    let mut map = HashMap::new();
    for (trk, title) in OST_TITLES {
        map.insert(normalize_title(title), trk);
    }
    map
}

fn match_console_extra_filename(norm: &str) -> Option<&'static str> {
    match norm {
        "madmewmew" | "mewmew" | "musmewmew" | "battlewithmadmewmew" => Some("mus_mewmew.ogg"),
        "dogcasino" | "musdogshrinexbox" => Some("mus_dogshrine_xbox.ogg"),
        "dogshrine" | "mysteriousshrine" | "musdogshrine1" => Some("mus_dogshrine_1.ogg"),
        "absolutelyoverfamiliarshrine" | "musdogshrine2" => Some("mus_dogshrine_2.ogg"),
        _ => None,
    }
}

fn collect_audio_from_dir_tree(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if name.starts_with('.') || name.eq_ignore_ascii_case(SOUNDTRACK_BACKUP_DIR) {
                continue;
            }
            if let Ok(sub) = fs::read_dir(&p) {
                for sub_entry in sub.flatten() {
                    let sp = sub_entry.path();
                    if is_supported_audio_file(&sp) {
                        files.push(sp);
                    }
                }
            }
        } else if is_supported_audio_file(&p) {
            files.push(p);
        }
    }
}

fn collect_audio_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect_audio_from_dir_tree(dir, &mut files);

    // Also include matching sibling Bonus folders (e.g. "UNDERTALE Soundtrack Bonus" alongside "UNDERTALE Soundtrack").
    if let (Some(parent), Some(dir_name)) = (
        dir.parent(),
        dir.file_name().and_then(|n| n.to_str()),
    ) {
        let dir_lower = dir_name.to_ascii_lowercase();
        if let Ok(siblings) = fs::read_dir(parent) {
            for sib in siblings.flatten() {
                let sp = sib.path();
                if !sp.is_dir() {
                    continue;
                }
                let Some(sib_name) = sp.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                let sib_lower = sib_name.to_ascii_lowercase();
                if sib_lower != dir_lower
                    && sib_lower.starts_with(&dir_lower)
                    && sib_lower.contains("bonus")
                {
                    collect_audio_from_dir_tree(&sp, &mut files);
                }
            }
        }
    }

    files.sort();
    files
}

fn prefer_source<K: Ord>(map: &mut BTreeMap<K, PathBuf>, key: K, candidate: PathBuf) {
    match map.get_mut(&key) {
        None => {
            map.insert(key, candidate);
        }
        Some(existing) => {
            if format_priority(&candidate) > format_priority(existing) {
                *existing = candidate;
            }
        }
    }
}

pub fn inspect_soundtrack_dir(dir: &Path) -> Result<SoundtrackPlan> {
    if !dir.is_dir() {
        bail!("Soundtrack folder does not exist: {}", dir.display());
    }

    let audio_files = collect_audio_files(dir);
    if audio_files.is_empty() {
        bail!(
            "No supported audio files (.flac, .wav, .ogg, .mp3, .m4a, .opus) found in {}",
            dir.display()
        );
    }

    let ost_title_map = build_ost_title_map();
    let ost_recipe_stems: HashSet<&str> = OST_RECIPES.iter().map(|r| r.game_stem).collect();

    let mut ost_sources: BTreeMap<u16, PathBuf> = BTreeMap::new();
    let mut direct_sources: BTreeMap<String, PathBuf> = BTreeMap::new();

    for path in &audio_files {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let lower_stem = stem.to_ascii_lowercase();

        // Priority 1: explicit internal Undertale stem (mus_<stem>.<ext>).
        if let Some(after_mus) = lower_stem.strip_prefix("mus_") {
            let out_name = format!("mus_{after_mus}.ogg");
            if ost_recipe_stems.contains(after_mus)
                || matches!(
                    after_mus,
                    "mewmew" | "dogshrine_xbox" | "dogshrine_1" | "dogshrine_2"
                )
            {
                prefer_source(&mut direct_sources, out_name, path.clone());
                continue;
            }
        }

        let tags = read_flac_vorbis_comments(path).unwrap_or_default();
        let (fn_candidates, fn_num) = title_candidates_from_filename(stem);

        let mut all_titles = Vec::new();
        if let Some(t) = &tags.title {
            all_titles.push(t.clone());
        }
        all_titles.extend(fn_candidates);

        // Priority 2: console extras (Mad Mew Mew, Dog Casino, Dog Shrine) by title.
        let mut matched_extra = false;
        for title in &all_titles {
            let norm = normalize_title(title);
            if let Some(out_name) = match_console_extra_filename(&norm) {
                prefer_source(&mut direct_sources, out_name.to_string(), path.clone());
                matched_extra = true;
                break;
            }
        }
        if matched_extra {
            continue;
        }

        // Priority 3: match against canonical OST titles (1..101).
        let mut matched_ost: Option<u16> = None;
        for title in &all_titles {
            let norm = normalize_title(title);
            if let Some(&trk) = ost_title_map.get(&norm) {
                matched_ost = Some(trk);
                break;
            }
        }

        // Priority 4: fall back to FLAC TRACKNUMBER or filename leading track number (1..101).
        if matched_ost.is_none() {
            if let Some(n) = tags.track_num.or(fn_num) {
                if (1..=101).contains(&n) {
                    matched_ost = Some(n);
                }
            }
        }

        if let Some(trk) = matched_ost {
            prefer_source(&mut ost_sources, trk, path.clone());
        }
    }

    let mut jobs = Vec::new();
    let mut covered_ost: BTreeSet<u16> = BTreeSet::new();
    let mut produced_files: BTreeSet<String> = BTreeSet::new();

    for (out_name, src) in &direct_sources {
        produced_files.insert(out_name.clone());
        jobs.push(TrackJob {
            out_filename: out_name.clone(),
            source_path: src.clone(),
            kind: TrackJobKind::DirectExtra,
        });
    }

    for (idx, recipe) in OST_RECIPES.iter().enumerate() {
        let out_name = recipe.out_filename();
        if produced_files.contains(&out_name) {
            continue;
        }
        if let Some(src) = ost_sources.get(&recipe.ost_track) {
            covered_ost.insert(recipe.ost_track);
            produced_files.insert(out_name.clone());
            jobs.push(TrackJob {
                out_filename: out_name,
                source_path: src.clone(),
                kind: TrackJobKind::OstRecipe(idx),
            });
        }
    }

    if jobs.is_empty() {
        bail!(
            "Could not match any Undertale soundtrack tracks inside {}",
            dir.display()
        );
    }

    let required_ost: BTreeSet<u16> = OST_RECIPES.iter().map(|r| r.ost_track).collect();
    let missing_ost_tracks: Vec<u16> = required_ost
        .difference(&covered_ost)
        .copied()
        .collect();
    let has_mewmew = jobs.iter().any(|j| j.out_filename == "mus_mewmew.ogg");

    let album_name = dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Soundtrack")
        .to_string();

    Ok(SoundtrackPlan {
        album_name,
        audio_files_scanned: audio_files.len(),
        matched_game_tracks: jobs.len(),
        has_mewmew,
        missing_ost_tracks,
        jobs,
    })
}

pub fn detect_soundtrack_dirs(game_dir: Option<&Path>) -> Vec<PathBuf> {
    let mut candidates: Vec<(usize, PathBuf)> = Vec::new();
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();

    let mut try_candidate = |p: PathBuf| {
        if !p.is_dir() {
            return;
        }
        let canon = fs::canonicalize(&p).unwrap_or(p);
        if !seen.insert(canon.clone()) {
            return;
        }
        if let Ok(plan) = inspect_soundtrack_dir(&canon) {
            if plan.matched_game_tracks >= 10 {
                candidates.push((plan.matched_game_tracks, canon));
            }
        }
    };

    if let Some(gd) = game_dir {
        for sub in ["Undertale soundtrack", "UNDERTALE Soundtrack", "ost", "OST"] {
            try_candidate(gd.join(sub));
        }
    }

    let mut roots = Vec::new();
    if let Some(audio) = dirs::audio_dir() {
        roots.push(audio);
    }
    if let Some(home) = dirs::home_dir() {
        let music = home.join("Music");
        if !roots.contains(&music) {
            roots.push(music);
        }
    }

    for root in roots {
        if !root.is_dir() {
            continue;
        }
        // Depth 1..3 under Music/ so nested artist/album layouts like Music/rufin/Toby Fox/UNDERTALE Soundtrack are discovered quickly.
        let mut frontier = vec![root];
        for _depth in 0..3 {
            let mut next = Vec::new();
            for parent in frontier {
                let Ok(entries) = fs::read_dir(&parent) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let path = entry.path();
                    if !path.is_dir() {
                        continue;
                    }
                    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                        continue;
                    };
                    if name.starts_with('.') {
                        continue;
                    }
                    let lower_name = name.to_ascii_lowercase();
                    let lower_parent = parent
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| n.to_ascii_lowercase())
                        .unwrap_or_default();
                    if lower_name.contains("undertale")
                        || lower_name.contains("toby")
                        || lower_parent.contains("undertale")
                        || lower_parent.contains("toby")
                    {
                        try_candidate(path.clone());
                    }
                    next.push(path);
                }
            }
            frontier = next;
        }
    }

    candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    candidates.into_iter().map(|(_, p)| p).collect()
}

pub fn find_ffmpeg() -> Result<PathBuf> {
    let candidates = if cfg!(target_os = "windows") {
        vec!["ffmpeg.exe", "ffmpeg"]
    } else {
        vec![
            "ffmpeg",
            "/usr/bin/ffmpeg",
            "/usr/local/bin/ffmpeg",
            "/opt/homebrew/bin/ffmpeg",
        ]
    };

    for cand in candidates {
        let p = PathBuf::from(cand);
        if p.is_absolute() {
            if p.is_file() {
                return Ok(p);
            }
            continue;
        }
        if let Ok(out) = Command::new(cand)
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
        {
            if out.success() {
                return Ok(p);
            }
        }
    }

    bail!("ffmpeg was not found on PATH. Install ffmpeg to convert FLAC/audio files into Undertale Ogg Vorbis tracks.")
}

fn decode_to_stereo_44100(ffmpeg: &Path, input: &Path) -> Result<Vec<i16>> {
    let output = Command::new(ffmpeg)
        .args(["-v", "error", "-nostdin", "-i"])
        .arg(input)
        .args(["-vn", "-ar", "44100", "-ac", "2", "-f", "s16le", "-"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .with_context(|| format!("Failed to invoke ffmpeg on {}", input.display()))?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        bail!(
            "ffmpeg failed decoding {}: {}",
            input.display(),
            err.trim()
        );
    }

    let raw = output.stdout;
    let aligned = raw.len() - (raw.len() % (CHANNELS * 2));
    let mut pcm = Vec::with_capacity(aligned / 2);
    for chunk in raw[..aligned].chunks_exact(2) {
        pcm.push(i16::from_le_bytes([chunk[0], chunk[1]]));
    }
    Ok(pcm)
}

fn encode_stereo_vorbis(
    ffmpeg: &Path,
    pcm: &[i16],
    input_sample_rate: u32,
    quality: u8,
    dest_ogg: &Path,
) -> Result<()> {
    let q_str = quality.min(10).to_string();
    let sr_str = input_sample_rate.to_string();
    let tmp_out = dest_ogg.with_extension("ogg.qol.tmp");
    if tmp_out.exists() {
        let _ = fs::remove_file(&tmp_out);
    }

    let mut child = Command::new(ffmpeg)
        .args(["-y", "-v", "error", "-nostdin", "-f", "s16le", "-ar"])
        .arg(&sr_str)
        .args(["-ac", "2", "-i", "-", "-ar", "44100", "-c:a", "libvorbis", "-q:a"])
        .arg(&q_str)
        .args(["-f", "ogg"])
        .arg(&tmp_out)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to spawn ffmpeg Vorbis encoder")?;

    {
        let mut stdin = child.stdin.take().context("Missing ffmpeg stdin pipe")?;
        let mut bytes = Vec::with_capacity(pcm.len() * 2);
        for &s in pcm {
            bytes.extend_from_slice(&s.to_le_bytes());
        }
        stdin
            .write_all(&bytes)
            .context("Failed writing PCM stream to ffmpeg")?;
    }

    let output = child.wait_with_output()?;
    if !output.status.success() {
        let _ = fs::remove_file(&tmp_out);
        let err = String::from_utf8_lossy(&output.stderr);
        bail!(
            "ffmpeg failed encoding {}: {}",
            dest_ogg.display(),
            err.trim()
        );
    }

    atomic_replace(&tmp_out, dest_ogg)?;
    Ok(())
}

fn atomic_replace(tmp_path: &Path, dest_path: &Path) -> Result<()> {
    #[cfg(not(target_os = "windows"))]
    {
        fs::rename(tmp_path, dest_path).with_context(|| {
            format!(
                "Failed moving {} to {}",
                tmp_path.display(),
                dest_path.display()
            )
        })?;
        Ok(())
    }

    #[cfg(target_os = "windows")]
    {
        if dest_path.exists() {
            let _ = fs::remove_file(dest_path);
        }
        fs::rename(tmp_path, dest_path).with_context(|| {
            format!(
                "Failed moving {} to {}",
                tmp_path.display(),
                dest_path.display()
            )
        })?;
        Ok(())
    }
}

pub fn effective_sample_rate(base_sr: u32, speed_pct: f64) -> u32 {
    if (speed_pct - 100.0).abs() <= 1e-6 {
        base_sr
    } else {
        ((base_sr as f64) * 100.0 / speed_pct).round().max(1000.0) as u32
    }
}

pub fn crop_pcm(pcm: &[i16], sr: u32, start_sec: f64, len_sec: f64) -> Vec<i16> {
    let total_frames = pcm.len() / CHANNELS;
    let start_frame = (start_sec * sr as f64).floor() as isize;
    let req_frames = if len_sec <= 0.0 {
        (total_frames as isize - start_frame).max(0) as usize
    } else {
        (len_sec * sr as f64).floor().max(1.0) as usize
    };
    if req_frames == 0 {
        return Vec::new();
    }

    let mut out = vec![0i16; req_frames * CHANNELS];
    let copy_start_dst = if start_frame < 0 {
        (-start_frame) as usize
    } else {
        0
    };
    let copy_start_src = start_frame.max(0) as usize;
    if copy_start_src < total_frames && copy_start_dst < req_frames {
        let frames_to_copy = (total_frames - copy_start_src).min(req_frames - copy_start_dst);
        out[copy_start_dst * CHANNELS..(copy_start_dst + frames_to_copy) * CHANNELS]
            .copy_from_slice(
                &pcm[copy_start_src * CHANNELS..(copy_start_src + frames_to_copy) * CHANNELS],
            );
    }
    out
}

pub fn amp_pcm(pcm: &mut [i16], gain_db: f64) {
    if gain_db.abs() <= 1e-6 {
        return;
    }
    let scale = 10.0_f64.powf(gain_db / 20.0) as f32;
    for s in pcm.iter_mut() {
        let v = ((*s as f32) * scale + 0.5).clamp(i16::MIN as f32, i16::MAX as f32);
        *s = v as i16;
    }
}

pub fn resample_linear_stereo(pcm: &[i16], src_sr: u32, dst_sr: u32) -> Vec<i16> {
    if src_sr == dst_sr || pcm.len() < CHANNELS {
        return pcm.to_vec();
    }
    let src_frames = pcm.len() / CHANNELS;
    let dst_frames =
        (((src_frames as f64) / src_sr as f64) * dst_sr as f64).ceil().max(1.0) as usize;
    let ratio = src_sr as f64 / dst_sr as f64;
    let mut out = Vec::with_capacity(dst_frames * CHANNELS);
    for i in 0..dst_frames {
        let pos = i as f64 * ratio;
        let idx0 = (pos.floor() as usize).min(src_frames - 1);
        let idx1 = (idx0 + 1).min(src_frames - 1);
        let frac = (pos - pos.floor()) as f32;
        for ch in 0..CHANNELS {
            let s0 = pcm[idx0 * CHANNELS + ch] as f32;
            let s1 = pcm[idx1 * CHANNELS + ch] as f32;
            let v = (s0 * (1.0 - frac) + s1 * frac).clamp(i16::MIN as f32, i16::MAX as f32);
            out.push(v as i16);
        }
    }
    out
}

fn apply_edge_crossfade(
    buf: &mut [i16],
    before_snapshot: &[i16],
    edge_frame: usize,
    trans_frames: usize,
    fade_in_new: bool,
) {
    if trans_frames == 0 {
        return;
    }
    let total_frames = buf.len().min(before_snapshot.len()) / CHANNELS;
    let (start_f, end_f) = if fade_in_new {
        let end = edge_frame + trans_frames;
        if end > total_frames {
            return;
        }
        (edge_frame, end)
    } else {
        if edge_frame < trans_frames || edge_frame > total_frames {
            return;
        }
        (edge_frame - trans_frames, edge_frame)
    };
    let span = end_f - start_f;
    if span == 0 {
        return;
    }
    for f in start_f..end_f {
        let raw_t = (f - start_f) as f32 / span as f32;
        let t = if fade_in_new { raw_t } else { 1.0 - raw_t };
        for ch in 0..CHANNELS {
            let idx = f * CHANNELS + ch;
            let old_v = before_snapshot[idx] as f32;
            let new_v = buf[idx] as f32;
            let blended = (old_v * (1.0 - t) + new_v * t + 0.5)
                .clamp(i16::MIN as f32, i16::MAX as f32);
            buf[idx] = blended as i16;
        }
    }
}

pub fn copy_with_crossfade(
    dst: &mut [i16],
    src: &[i16],
    sr: u32,
    src_sec: f64,
    dst_sec: f64,
    len_sec: f64,
    trans_sec: f64,
) {
    let dst_frames = dst.len() / CHANNELS;
    let src_frames = src.len() / CHANNELS;
    if dst_frames == 0 || src_frames == 0 {
        return;
    }

    let trans_half = ((trans_sec / 2.0) * sr as f64).floor().max(0.0) as isize;
    let mut ssp = (src_sec * sr as f64).floor() as isize;
    let mut sdp = (dst_sec * sr as f64).floor() as isize;
    let mut slen = if len_sec < 0.0 {
        (dst_frames as isize) + (len_sec * sr as f64).floor() as isize - sdp
    } else if len_sec == 0.0 {
        (dst_frames as isize - sdp).min(src_frames as isize - ssp)
    } else {
        (len_sec * sr as f64).floor() as isize
    };

    if sdp < 0 {
        ssp -= sdp;
        slen += sdp;
        sdp = 0;
    }
    if slen <= 0 || sdp >= dst_frames as isize {
        return;
    }

    let snapshot = dst.to_vec();
    let trans = trans_half.min(slen);
    if trans > 0 {
        ssp -= trans;
        sdp -= trans;
        slen += trans * 2;
    }

    // Clamp negative destination start introduced by transition margin.
    if sdp < 0 {
        ssp -= sdp;
        slen += sdp;
        sdp = 0;
    }

    let sdp_u = (sdp as usize).min(dst_frames);
    let max_dst_len = (slen.max(0) as usize).min(dst_frames - sdp_u);

    if ssp < 0 {
        let zero_frames = ((-ssp) as usize).min(max_dst_len);
        dst[sdp_u * CHANNELS..(sdp_u + zero_frames) * CHANNELS].fill(0);
        let shift_ssp = 0usize;
        let rem_sdp = sdp_u + zero_frames;
        let rem_len = max_dst_len - zero_frames;
        let copy_frames = rem_len.min(src_frames.saturating_sub(shift_ssp));
        if copy_frames > 0 {
            dst[rem_sdp * CHANNELS..(rem_sdp + copy_frames) * CHANNELS]
                .copy_from_slice(&src[shift_ssp * CHANNELS..(shift_ssp + copy_frames) * CHANNELS]);
        }
        let edge_end = (rem_sdp + copy_frames).min(sdp_u + max_dst_len);
        if edge_end < sdp_u + max_dst_len {
            dst[edge_end * CHANNELS..(sdp_u + max_dst_len) * CHANNELS].fill(0);
        }
    } else {
        let ssp_u = ssp as usize;
        if ssp_u >= src_frames {
            dst[sdp_u * CHANNELS..(sdp_u + max_dst_len) * CHANNELS].fill(0);
        } else {
            let copy_frames = max_dst_len.min(src_frames - ssp_u);
            dst[sdp_u * CHANNELS..(sdp_u + copy_frames) * CHANNELS]
                .copy_from_slice(&src[ssp_u * CHANNELS..(ssp_u + copy_frames) * CHANNELS]);
            if copy_frames < max_dst_len {
                dst[(sdp_u + copy_frames) * CHANNELS..(sdp_u + max_dst_len) * CHANNELS].fill(0);
            }
        }
    }

    let trans_full = (trans.max(0) as usize) * 2;
    apply_edge_crossfade(dst, &snapshot, sdp_u, trans_full, true);
    apply_edge_crossfade(dst, &snapshot, sdp_u + max_dst_len, trans_full, false);
}

pub fn rotate_right(pcm: &mut [i16], sr: u32, start_sec: f64, shift_sec: f64, len_sec: f64) {
    let total_frames = pcm.len() / CHANNELS;
    if total_frames == 0 {
        return;
    }
    let start_frame = ((start_sec * sr as f64).floor().max(0.0) as usize).min(total_frames);
    let region_frames = if len_sec <= 0.0 {
        total_frames - start_frame
    } else {
        ((len_sec * sr as f64).floor().max(0.0) as usize).min(total_frames - start_frame)
    };
    if region_frames <= 1 {
        return;
    }
    let shift_frames = ((shift_sec * sr as f64).floor().max(0.0) as usize) % region_frames;
    if shift_frames == 0 {
        return;
    }
    let region = &mut pcm[start_frame * CHANNELS..(start_frame + region_frames) * CHANNELS];
    region.rotate_right(shift_frames * CHANNELS);
}

fn process_ost_recipe(
    ffmpeg: &Path,
    source_audio: &Path,
    stock_ogg: Option<&Path>,
    recipe: &TrackRecipe,
    dest_ogg: &Path,
    quality: u8,
) -> Result<()> {
    let mut pcm = decode_to_stereo_44100(ffmpeg, source_audio)?;
    if recipe.start_sec != 0.0 || recipe.len_sec != 0.0 {
        pcm = crop_pcm(&pcm, SAMPLE_RATE, recipe.start_sec, recipe.len_sec);
    }
    amp_pcm(&mut pcm, recipe.gain_db);
    let eff_sr = effective_sample_rate(SAMPLE_RATE, recipe.speed_pct);

    let mut stock_pcm_cache: Option<Vec<i16>> = None;
    for splice in recipe.splices {
        match *splice {
            SpliceOp::CopySelf {
                src_sec,
                dst_sec,
                len_sec,
            } => {
                let self_copy = pcm.clone();
                copy_with_crossfade(
                    &mut pcm,
                    &self_copy,
                    eff_sr,
                    src_sec,
                    dst_sec,
                    len_sec,
                    CROSSFADE_SEC,
                );
            }
            SpliceOp::CopyStock {
                src_sec,
                dst_sec,
                len_sec,
            } => {
                if let Some(stock_path) = stock_ogg {
                    if stock_pcm_cache.is_none() && stock_path.is_file() {
                        stock_pcm_cache = Some(decode_to_stereo_44100(ffmpeg, stock_path)?);
                    }
                    if let Some(stock) = &stock_pcm_cache {
                        copy_with_crossfade(
                            &mut pcm,
                            stock,
                            eff_sr,
                            src_sec,
                            dst_sec,
                            len_sec,
                            CROSSFADE_SEC,
                        );
                    }
                }
            }
            SpliceOp::CopyStockResampled {
                src_sec,
                dst_sec,
                len_sec,
            } => {
                if let Some(stock_path) = stock_ogg {
                    if stock_pcm_cache.is_none() && stock_path.is_file() {
                        let raw_stock = decode_to_stereo_44100(ffmpeg, stock_path)?;
                        stock_pcm_cache = Some(resample_linear_stereo(&raw_stock, SAMPLE_RATE, eff_sr));
                    }
                    if let Some(stock) = &stock_pcm_cache {
                        copy_with_crossfade(
                            &mut pcm,
                            stock,
                            eff_sr,
                            src_sec,
                            dst_sec,
                            len_sec,
                            CROSSFADE_SEC,
                        );
                    }
                }
            }
            SpliceOp::RotateRight {
                start_sec,
                shift_sec,
                len_sec,
            } => {
                rotate_right(&mut pcm, eff_sr, start_sec, shift_sec, len_sec);
            }
        }
    }

    encode_stereo_vorbis(ffmpeg, &pcm, eff_sr, quality, dest_ogg)
}

fn process_direct_extra(
    ffmpeg: &Path,
    source_audio: &Path,
    dest_ogg: &Path,
    quality: u8,
) -> Result<()> {
    let q_str = quality.min(10).to_string();
    let tmp_out = dest_ogg.with_extension("ogg.qol.tmp");
    if tmp_out.exists() {
        let _ = fs::remove_file(&tmp_out);
    }

    let output = Command::new(ffmpeg)
        .args(["-y", "-v", "error", "-nostdin", "-i"])
        .arg(source_audio)
        .args(["-vn", "-ar", "44100", "-ac", "2", "-c:a", "libvorbis", "-q:a"])
        .arg(&q_str)
        .args(["-f", "ogg"])
        .arg(&tmp_out)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .with_context(|| format!("Failed invoking ffmpeg for {}", source_audio.display()))?;

    if !output.status.success() {
        let _ = fs::remove_file(&tmp_out);
        let err = String::from_utf8_lossy(&output.stderr);
        bail!(
            "ffmpeg failed encoding {}: {}",
            dest_ogg.display(),
            err.trim()
        );
    }
    atomic_replace(&tmp_out, dest_ogg)
}

pub fn read_soundtrack_meta(game_dir: &Path) -> Option<SoundtrackMeta> {
    let meta_path = game_dir.join(SOUNDTRACK_BACKUP_DIR).join(SOUNDTRACK_META_FILE);
    let raw = fs::read_to_string(meta_path).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn install_soundtrack(
    game_dir: &Path,
    soundtrack_dir: &Path,
    quality: u8,
    log: &mut dyn FnMut(&str),
) -> Result<SoundtrackMeta> {
    if !game_dir.is_dir() {
        bail!("Undertale folder does not exist: {}", game_dir.display());
    }
    let ffmpeg = find_ffmpeg()?;
    let plan = inspect_soundtrack_dir(soundtrack_dir)?;

    log(&format!(
        "Soundtrack scan: {} audio file(s) in '{}' -> {} game tracks matched (Mad Mew Mew: {}).",
        plan.audio_files_scanned,
        plan.album_name,
        plan.matched_game_tracks,
        if plan.has_mewmew {
            "found"
        } else {
            "not in album; keeping fallback"
        }
    ));
    if !plan.missing_ost_tracks.is_empty() {
        let preview: Vec<String> = plan
            .missing_ost_tracks
            .iter()
            .take(10)
            .map(|n| n.to_string())
            .collect();
        log(&format!(
            "Missing OST track numbers (keeping vanilla files): {}{}",
            preview.join(", "),
            if plan.missing_ost_tracks.len() > 10 {
                ", ..."
            } else {
                ""
            }
        ));
    }

    let backup_dir = game_dir.join(SOUNDTRACK_BACKUP_DIR);
    fs::create_dir_all(&backup_dir).with_context(|| {
        format!(
            "Failed to create soundtrack backup folder {}",
            backup_dir.display()
        )
    })?;

    let mut prev_extra: BTreeSet<String> = read_soundtrack_meta(game_dir)
        .map(|m| m.extra_files.into_iter().collect())
        .unwrap_or_default();
    let mut backed_up: BTreeSet<String> = read_soundtrack_meta(game_dir)
        .map(|m| m.backed_up_files.into_iter().collect())
        .unwrap_or_default();

    // Ensure vanilla originals are backed up safely before any replacement starts.
    for job in &plan.jobs {
        let target = game_dir.join(&job.out_filename);
        let bak = backup_dir.join(&job.out_filename);
        if target.is_file() && !bak.is_file() && !prev_extra.contains(&job.out_filename) {
            fs::copy(&target, &bak).with_context(|| {
                format!("Failed to back up vanilla track {}", target.display())
            })?;
            backed_up.insert(job.out_filename.clone());
        } else if bak.is_file() {
            backed_up.insert(job.out_filename.clone());
        } else if !target.exists() {
            prev_extra.insert(job.out_filename.clone());
        }
    }

    let total = plan.jobs.len();
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(2)
        .clamp(1, 6);
    log(&format!(
        "Converting {total} tracks to Vorbis (q={quality}) using {workers} worker thread(s)..."
    ));

    let next_idx = AtomicUsize::new(0);
    let completed = AtomicUsize::new(0);
    let first_err: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    let (tx, rx) = mpsc::channel::<String>();

    std::thread::scope(|scope| {
        let first_err_ref = &first_err;
        let next_idx_ref = &next_idx;
        let completed_ref = &completed;
        let jobs_ref = &plan.jobs;
        let backup_dir_ref = &backup_dir;
        let ffmpeg_ref = &ffmpeg;
        for _ in 0..workers {
            let worker_tx = tx.clone();
            scope.spawn(move || loop {
                if first_err_ref.lock().unwrap().is_some() {
                    break;
                }
                let idx = next_idx_ref.fetch_add(1, Ordering::Relaxed);
                if idx >= jobs_ref.len() {
                    break;
                }
                let job = &jobs_ref[idx];
                let dest_ogg = game_dir.join(&job.out_filename);
                let bak_ogg = backup_dir_ref.join(&job.out_filename);
                let stock_ogg = if bak_ogg.is_file() {
                    Some(bak_ogg.as_path())
                } else if dest_ogg.is_file() {
                    Some(dest_ogg.as_path())
                } else {
                    None
                };

                let res = match &job.kind {
                    TrackJobKind::OstRecipe(ridx) => process_ost_recipe(
                        ffmpeg_ref,
                        &job.source_path,
                        stock_ogg,
                        &OST_RECIPES[*ridx],
                        &dest_ogg,
                        quality,
                    ),
                    TrackJobKind::DirectExtra => {
                        process_direct_extra(ffmpeg_ref, &job.source_path, &dest_ogg, quality)
                    }
                };

                if let Err(e) = res {
                    let mut guard = first_err_ref.lock().unwrap();
                    if guard.is_none() {
                        *guard = Some(e);
                    }
                    break;
                }

                let done = completed_ref.fetch_add(1, Ordering::Relaxed) + 1;
                if done == total || done % 20 == 0 {
                    let _ = worker_tx.send(format!(
                        "Converted soundtrack: {done}/{total} tracks ({})...",
                        job.out_filename
                    ));
                }
            });
        }
        drop(tx);
        for msg in rx {
            log(&msg);
        }
    });

    if let Some(err) = first_err.into_inner().unwrap() {
        return Err(err);
    }

    let meta = SoundtrackMeta {
        album_name: plan.album_name,
        replaced_count: total,
        has_mewmew: plan.has_mewmew,
        extra_files: prev_extra.into_iter().collect(),
        backed_up_files: backed_up.into_iter().collect(),
    };
    let meta_json = serde_json::to_string_pretty(&meta)?;
    fs::write(backup_dir.join(SOUNDTRACK_META_FILE), format!("{meta_json}\n"))
        .context("Failed to write soundtrack metadata")?;
    Ok(meta)
}

pub fn restore_soundtrack(game_dir: &Path, log: &mut dyn FnMut(&str)) -> Result<usize> {
    let backup_dir = game_dir.join(SOUNDTRACK_BACKUP_DIR);
    if !backup_dir.is_dir() {
        return Ok(0);
    }

    let meta = read_soundtrack_meta(game_dir);
    let mut restored = 0usize;

    for entry in fs::read_dir(&backup_dir)
        .with_context(|| format!("Failed reading {}", backup_dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !path.is_file() || !name.to_ascii_lowercase().ends_with(".ogg") {
            continue;
        }
        let dest = game_dir.join(name);
        let tmp = game_dir.join(format!("{name}.restore.tmp"));
        fs::copy(&path, &tmp)
            .with_context(|| format!("Failed copying backup track {}", path.display()))?;
        atomic_replace(&tmp, &dest)?;
        restored += 1;
    }

    if let Some(meta) = meta {
        for extra in meta.extra_files {
            let p = game_dir.join(extra);
            if p.is_file() {
                let _ = fs::remove_file(p);
            }
        }
    }

    fs::remove_dir_all(&backup_dir).with_context(|| {
        format!(
            "Failed removing soundtrack backup directory {}",
            backup_dir.display()
        )
    })?;
    log(&format!("Restored {restored} original soundtrack track(s)."));
    Ok(restored)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_synthetic_flac_with_comments(track: &str, title: &str) -> Vec<u8> {
        let mut comment_payload = Vec::new();
        let vendor = b"test";
        comment_payload.extend_from_slice(&(vendor.len() as u32).to_le_bytes());
        comment_payload.extend_from_slice(vendor);

        let entries = [format!("TRACKNUMBER={track}"), format!("TITLE={title}")];
        comment_payload.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        for entry in entries {
            comment_payload.extend_from_slice(&(entry.len() as u32).to_le_bytes());
            comment_payload.extend_from_slice(entry.as_bytes());
        }

        let len = comment_payload.len();
        let mut out = Vec::from(*b"fLaC");
        out.push(0x80 | 4); // last block, type 4 (VORBIS_COMMENT)
        out.push(((len >> 16) & 0xFF) as u8);
        out.push(((len >> 8) & 0xFF) as u8);
        out.push((len & 0xFF) as u8);
        out.extend_from_slice(&comment_payload);
        while out.len() < 256 {
            out.push(0);
        }
        out
    }

    #[test]
    fn parses_flac_vorbis_comment_metadata() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("track.flac");
        fs::write(&p, build_synthetic_flac_with_comments("100/101", "MEGALOVANIA")).unwrap();
        let tags = read_flac_vorbis_comments(&p).unwrap();
        assert_eq!(tags.track_num, Some(100));
        assert_eq!(tags.title.as_deref(), Some("MEGALOVANIA"));
    }

    #[test]
    fn matches_mad_mew_mew_and_ignores_junk_files() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();

        fs::write(
            dir.join("Toby Fox - Ruins.flac"),
            build_synthetic_flac_with_comments("5", "Ruins"),
        )
        .unwrap();
        fs::write(
            dir.join("Toby Fox - Wrong Enemy !.flac"),
            build_synthetic_flac_with_comments("60", "Wrong Enemy !?"),
        )
        .unwrap();
        fs::write(
            dir.join("102 Mad Mew Mew.flac"),
            build_synthetic_flac_with_comments("102", "Mad Mew Mew"),
        )
        .unwrap();
        // Junk files that must be ignored cleanly
        fs::write(dir.join("tmpphyn3525"), vec![0u8; 4096]).unwrap();
        fs::write(dir.join("Toby Fox - Ruins.lrc"), vec![0u8; 256]).unwrap();
        fs::write(dir.join("empty.flac"), []).unwrap();

        let plan = inspect_soundtrack_dir(dir).unwrap();
        assert_eq!(plan.audio_files_scanned, 3);
        assert!(plan.has_mewmew);
        assert!(plan.jobs.iter().any(|j| j.out_filename == "mus_ruins.ogg"));
        assert!(plan
            .jobs
            .iter()
            .any(|j| j.out_filename == "mus_wrongworld.ogg"));
        assert!(plan.jobs.iter().any(|j| j.out_filename == "mus_mewmew.ogg"));
    }

    #[test]
    fn scans_real_user_flac_album_if_present() {
        let Some(album_var) = std::env::var_os("UNDERTALE_OST_DIR") else {
            return;
        };
        let album = Path::new(&album_var);
        if !album.is_dir() {
            return;
        }
        let bonus_var = std::env::var_os("UNDERTALE_OST_BONUS_DIR");
        let bonus = bonus_var.as_deref().map(Path::new);
        let plan = inspect_soundtrack_dir(album).unwrap();
        assert!(plan.missing_ost_tracks.is_empty());
        if bonus.is_some_and(|b| b.is_dir()) {
            assert_eq!(plan.audio_files_scanned, 109);
            assert_eq!(plan.matched_game_tracks, OST_RECIPES.len() + 3);
            assert!(plan.has_mewmew);
            assert!(plan.jobs.iter().any(|j| j.out_filename == "mus_mewmew.ogg"));
            assert!(plan.jobs.iter().any(|j| j.out_filename == "mus_dogshrine_1.ogg"));
            assert!(plan.jobs.iter().any(|j| j.out_filename == "mus_dogshrine_2.ogg"));
        } else {
            assert_eq!(plan.audio_files_scanned, 101);
            assert_eq!(plan.matched_game_tracks, OST_RECIPES.len());
            assert!(!plan.has_mewmew);
        }

        let detected = detect_soundtrack_dirs(None);
        let canon_album = fs::canonicalize(album).unwrap_or_else(|_| album.to_path_buf());
        assert!(detected.iter().any(|d| d == &canon_album || d == album));
    }

    #[test]
    fn dsp_primitives_transform_samples_accurately() {
        let pcm: Vec<i16> = (0..10).flat_map(|i| [i * 100, -i * 100]).collect();
        let cropped = crop_pcm(&pcm, 10, 0.2, 0.5);
        assert_eq!(cropped.len(), 10);
        assert_eq!(cropped[0], 200);
        assert_eq!(cropped[8], 600);

        let mut scaled = vec![1000i16, -1000i16];
        amp_pcm(&mut scaled, 6.0206);
        assert!((scaled[0] - 2000).abs() <= 2);
        assert!((scaled[1] + 2000).abs() <= 2);

        let mut rot: Vec<i16> = (1..=4).flat_map(|i| [i, i]).collect();
        rotate_right(&mut rot, 4, 0.0, 0.25, 0.0);
        assert_eq!(rot, vec![4, 4, 1, 1, 2, 2, 3, 3]);

        assert_eq!(effective_sample_rate(44100, 89.5), 49274);
        assert_eq!(effective_sample_rate(44100, 100.0), 44100);
    }

    #[test]
    fn converts_splices_and_restores_in_isolated_temp_dir() {
        let (Some(album_var), Some(steam_var)) = (
            std::env::var_os("UNDERTALE_OST_DIR"),
            std::env::var_os("UNDERTALE_STEAM_DIR"),
        ) else {
            return;
        };
        let album = Path::new(&album_var);
        let vanilla_dir = Path::new(&steam_var);
        if !album.is_dir() || !vanilla_dir.is_dir() || find_ffmpeg().is_err() {
            return;
        }

        let ost_tmp = tempfile::tempdir().unwrap();
        let game_tmp = tempfile::tempdir().unwrap();

        // Copy 3 representative FLACs (normal, pitch-shifted+rotated, and spliced+stock-patched)
        // plus a Mad Mew Mew track into an isolated mini-album.
        fs::copy(
            album.join("Toby Fox - Once Upon a Time.flac"),
            ost_tmp.path().join("Toby Fox - Once Upon a Time.flac"),
        )
        .unwrap();
        fs::copy(
            album.join("Toby Fox - Ruins.flac"),
            ost_tmp.path().join("Toby Fox - Ruins.flac"),
        )
        .unwrap();
        fs::copy(
            album.join("Toby Fox - Dummy!.flac"),
            ost_tmp.path().join("Toby Fox - Mad Mew Mew.flac"),
        )
        .unwrap();

        for name in ["mus_story.ogg", "mus_ruins.ogg"] {
            let src = vanilla_dir.join(name);
            if src.is_file() {
                fs::copy(src, game_tmp.path().join(name)).unwrap();
            }
        }
        let orig_ruins = fs::read(game_tmp.path().join("mus_ruins.ogg")).unwrap();

        let mut logs = Vec::new();
        let meta = install_soundtrack(game_tmp.path(), ost_tmp.path(), 8, &mut |m| {
            logs.push(m.to_string())
        })
        .unwrap();

        assert!(meta.has_mewmew);
        assert_eq!(meta.replaced_count, 3);
        assert!(game_tmp.path().join("mus_story.ogg").is_file());
        assert!(game_tmp.path().join("mus_ruins.ogg").is_file());
        assert!(game_tmp.path().join("mus_mewmew.ogg").is_file());
        assert_ne!(fs::read(game_tmp.path().join("mus_ruins.ogg")).unwrap(), orig_ruins);

        let restored = restore_soundtrack(game_tmp.path(), &mut |m| logs.push(m.to_string())).unwrap();
        assert_eq!(restored, 2);
        assert_eq!(fs::read(game_tmp.path().join("mus_ruins.ogg")).unwrap(), orig_ruins);
        assert!(!game_tmp.path().join("mus_mewmew.ogg").exists());
        assert!(!game_tmp.path().join(SOUNDTRACK_BACKUP_DIR).exists());
    }
}
