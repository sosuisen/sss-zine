use drawing_function_sdk::{Arguments, Choice};

#[derive(Arguments)]
#[drawing_function(namespace = "example", name = "星", plugin_version = 1)]
struct Star {
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field0: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field1: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field2: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field3: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field4: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field5: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field6: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field7: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field8: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field9: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field10: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field11: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field12: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field13: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field14: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field15: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field16: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field17: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field18: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field19: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field20: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field21: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field22: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field23: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field24: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field25: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field26: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field27: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field28: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field29: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field30: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field31: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field32: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field33: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field34: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field35: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field36: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field37: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field38: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field39: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field40: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field41: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field42: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field43: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field44: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field45: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field46: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field47: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field48: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field49: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field50: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field51: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field52: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field53: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field54: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field55: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field56: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field57: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field58: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field59: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field60: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field61: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field62: i32,
    #[field(label = "数", min = 1, max = 3, default = 2)]
    field63: i32,
}

#[derive(Choice)]
enum Line {
    #[label("項目")]
    Item0,
    #[label("項目")]
    Item1,
    #[label("項目")]
    Item2,
    #[label("項目")]
    Item3,
    #[label("項目")]
    Item4,
    #[label("項目")]
    Item5,
    #[label("項目")]
    Item6,
    #[label("項目")]
    Item7,
    #[label("項目")]
    Item8,
    #[label("項目")]
    Item9,
    #[label("項目")]
    Item10,
    #[label("項目")]
    Item11,
    #[label("項目")]
    Item12,
    #[label("項目")]
    Item13,
    #[label("項目")]
    Item14,
    #[label("項目")]
    Item15,
    #[label("項目")]
    Item16,
    #[label("項目")]
    Item17,
    #[label("項目")]
    Item18,
    #[label("項目")]
    Item19,
    #[label("項目")]
    Item20,
    #[label("項目")]
    Item21,
    #[label("項目")]
    Item22,
    #[label("項目")]
    Item23,
    #[label("項目")]
    Item24,
    #[label("項目")]
    Item25,
    #[label("項目")]
    Item26,
    #[label("項目")]
    Item27,
    #[label("項目")]
    Item28,
    #[label("項目")]
    Item29,
    #[label("項目")]
    Item30,
    #[label("項目")]
    Item31,
    #[label("項目")]
    Item32,
    #[label("項目")]
    Item33,
    #[label("項目")]
    Item34,
    #[label("項目")]
    Item35,
    #[label("項目")]
    Item36,
    #[label("項目")]
    Item37,
    #[label("項目")]
    Item38,
    #[label("項目")]
    Item39,
    #[label("項目")]
    Item40,
    #[label("項目")]
    Item41,
    #[label("項目")]
    Item42,
    #[label("項目")]
    Item43,
    #[label("項目")]
    Item44,
    #[label("項目")]
    Item45,
    #[label("項目")]
    Item46,
    #[label("項目")]
    Item47,
    #[label("項目")]
    Item48,
    #[label("項目")]
    Item49,
    #[label("項目")]
    Item50,
    #[label("項目")]
    Item51,
    #[label("項目")]
    Item52,
    #[label("項目")]
    Item53,
    #[label("項目")]
    Item54,
    #[label("項目")]
    Item55,
    #[label("項目")]
    Item56,
    #[label("項目")]
    Item57,
    #[label("項目")]
    Item58,
    #[label("項目")]
    Item59,
    #[label("項目")]
    Item60,
    #[label("項目")]
    Item61,
    #[label("項目")]
    Item62,
    #[label("項目")]
    Item63,
    #[label("項目")]
    Item64,
    #[label("項目")]
    Item65,
    #[label("項目")]
    Item66,
    #[label("項目")]
    Item67,
    #[label("項目")]
    Item68,
    #[label("項目")]
    Item69,
    #[label("項目")]
    Item70,
    #[label("項目")]
    Item71,
    #[label("項目")]
    Item72,
    #[label("項目")]
    Item73,
    #[label("項目")]
    Item74,
    #[label("項目")]
    Item75,
    #[label("項目")]
    Item76,
    #[label("項目")]
    Item77,
    #[label("項目")]
    Item78,
    #[label("項目")]
    Item79,
    #[label("項目")]
    Item80,
    #[label("項目")]
    Item81,
    #[label("項目")]
    Item82,
    #[label("項目")]
    Item83,
    #[label("項目")]
    Item84,
    #[label("項目")]
    Item85,
    #[label("項目")]
    Item86,
    #[label("項目")]
    Item87,
    #[label("項目")]
    Item88,
    #[label("項目")]
    Item89,
    #[label("項目")]
    Item90,
    #[label("項目")]
    Item91,
    #[label("項目")]
    Item92,
    #[label("項目")]
    Item93,
    #[label("項目")]
    Item94,
    #[label("項目")]
    Item95,
    #[label("項目")]
    Item96,
    #[label("項目")]
    Item97,
    #[label("項目")]
    Item98,
    #[label("項目")]
    Item99,
    #[label("項目")]
    Item100,
    #[label("項目")]
    Item101,
    #[label("項目")]
    Item102,
    #[label("項目")]
    Item103,
    #[label("項目")]
    Item104,
    #[label("項目")]
    Item105,
    #[label("項目")]
    Item106,
    #[label("項目")]
    Item107,
    #[label("項目")]
    Item108,
    #[label("項目")]
    Item109,
    #[label("項目")]
    Item110,
    #[label("項目")]
    Item111,
    #[label("項目")]
    Item112,
    #[label("項目")]
    Item113,
    #[label("項目")]
    Item114,
    #[label("項目")]
    Item115,
    #[label("項目")]
    Item116,
    #[label("項目")]
    Item117,
    #[label("項目")]
    Item118,
    #[label("項目")]
    Item119,
    #[label("項目")]
    Item120,
    #[label("項目")]
    Item121,
    #[label("項目")]
    Item122,
    #[label("項目")]
    Item123,
    #[label("項目")]
    Item124,
    #[label("項目")]
    Item125,
    #[label("項目")]
    Item126,
    #[label("項目")]
    Item127,
    #[label("項目")]
    Item128,
    #[label("項目")]
    Item129,
    #[label("項目")]
    Item130,
    #[label("項目")]
    Item131,
    #[label("項目")]
    Item132,
    #[label("項目")]
    Item133,
    #[label("項目")]
    Item134,
    #[label("項目")]
    Item135,
    #[label("項目")]
    Item136,
    #[label("項目")]
    Item137,
    #[label("項目")]
    Item138,
    #[label("項目")]
    Item139,
    #[label("項目")]
    Item140,
    #[label("項目")]
    Item141,
    #[label("項目")]
    Item142,
    #[label("項目")]
    Item143,
    #[label("項目")]
    Item144,
    #[label("項目")]
    Item145,
    #[label("項目")]
    Item146,
    #[label("項目")]
    Item147,
    #[label("項目")]
    Item148,
    #[label("項目")]
    Item149,
    #[label("項目")]
    Item150,
    #[label("項目")]
    Item151,
    #[label("項目")]
    Item152,
    #[label("項目")]
    Item153,
    #[label("項目")]
    Item154,
    #[label("項目")]
    Item155,
    #[label("項目")]
    Item156,
    #[label("項目")]
    Item157,
    #[label("項目")]
    Item158,
    #[label("項目")]
    Item159,
    #[label("項目")]
    Item160,
    #[label("項目")]
    Item161,
    #[label("項目")]
    Item162,
    #[label("項目")]
    Item163,
    #[label("項目")]
    Item164,
    #[label("項目")]
    Item165,
    #[label("項目")]
    Item166,
    #[label("項目")]
    Item167,
    #[label("項目")]
    Item168,
    #[label("項目")]
    Item169,
    #[label("項目")]
    Item170,
    #[label("項目")]
    Item171,
    #[label("項目")]
    Item172,
    #[label("項目")]
    Item173,
    #[label("項目")]
    Item174,
    #[label("項目")]
    Item175,
    #[label("項目")]
    Item176,
    #[label("項目")]
    Item177,
    #[label("項目")]
    Item178,
    #[label("項目")]
    Item179,
    #[label("項目")]
    Item180,
    #[label("項目")]
    Item181,
    #[label("項目")]
    Item182,
    #[label("項目")]
    Item183,
    #[label("項目")]
    Item184,
    #[label("項目")]
    Item185,
    #[label("項目")]
    Item186,
    #[label("項目")]
    Item187,
    #[label("項目")]
    Item188,
    #[label("項目")]
    Item189,
    #[label("項目")]
    Item190,
    #[label("項目")]
    Item191,
    #[label("項目")]
    Item192,
    #[label("項目")]
    Item193,
    #[label("項目")]
    Item194,
    #[label("項目")]
    Item195,
    #[label("項目")]
    Item196,
    #[label("項目")]
    Item197,
    #[label("項目")]
    Item198,
    #[label("項目")]
    Item199,
    #[label("項目")]
    Item200,
    #[label("項目")]
    Item201,
    #[label("項目")]
    Item202,
    #[label("項目")]
    Item203,
    #[label("項目")]
    Item204,
    #[label("項目")]
    Item205,
    #[label("項目")]
    Item206,
    #[label("項目")]
    Item207,
    #[label("項目")]
    Item208,
    #[label("項目")]
    Item209,
    #[label("項目")]
    Item210,
    #[label("項目")]
    Item211,
    #[label("項目")]
    Item212,
    #[label("項目")]
    Item213,
    #[label("項目")]
    Item214,
    #[label("項目")]
    Item215,
    #[label("項目")]
    Item216,
    #[label("項目")]
    Item217,
    #[label("項目")]
    Item218,
    #[label("項目")]
    Item219,
    #[label("項目")]
    Item220,
    #[label("項目")]
    Item221,
    #[label("項目")]
    Item222,
    #[label("項目")]
    Item223,
    #[label("項目")]
    Item224,
    #[label("項目")]
    Item225,
    #[label("項目")]
    Item226,
    #[label("項目")]
    Item227,
    #[label("項目")]
    Item228,
    #[label("項目")]
    Item229,
    #[label("項目")]
    Item230,
    #[label("項目")]
    Item231,
    #[label("項目")]
    Item232,
    #[label("項目")]
    Item233,
    #[label("項目")]
    Item234,
    #[label("項目")]
    Item235,
    #[label("項目")]
    Item236,
    #[label("項目")]
    Item237,
    #[label("項目")]
    Item238,
    #[label("項目")]
    Item239,
    #[label("項目")]
    Item240,
    #[label("項目")]
    Item241,
    #[label("項目")]
    Item242,
    #[label("項目")]
    Item243,
    #[label("項目")]
    Item244,
    #[label("項目")]
    Item245,
    #[label("項目")]
    Item246,
    #[label("項目")]
    Item247,
    #[label("項目")]
    Item248,
    #[label("項目")]
    Item249,
    #[label("項目")]
    Item250,
    #[label("項目")]
    Item251,
    #[label("項目")]
    Item252,
    #[label("項目")]
    Item253,
    #[label("項目")]
    Item254,
    #[label("項目")]
    Item255,
}

fn main() {
    assert_eq!(Star::fields().len(), 64);
    assert_eq!(Line::items().len(), 256);
}
