//! Everybody has a name of his own; it follows from the seed, so it needs no place in a save.

use crate::Lang;

fn first(kind: &str) -> &'static [&'static str] {
    match kind {
        "moldling" => &["Digby", "Mulle", "Pebble", "Clod", "Nib", "Grub", "Tunnie", "Crumb", "Wick", "Muddle", "Spud", "Dot"],
        "slagmaw" => &["Cinders", "Grumf", "Sootsnout", "Bellows", "Ingot", "Kettle", "Brasa", "Hamlet"],
        "rotcap" => &["Morel", "Truffle", "Portobella", "Musty", "Kantarel", "Sporville", "Chester", "Mildew"],
        "gloomwing" => &["Dusk", "Lampinella", "Flit", "Velveteen", "Natalia", "Moira", "Sashay", "Lint"],
        "gravelback" => &["Boulderick", "Slate", "Granita", "Flint", "Mossworth", "Cobble", "Rubble", "Basalt"],
        "lanternjaw" => &["Glim", "Angela", "Finnegan", "Dimsey", "Bulb", "Trench", "Lux", "Watt"],
        "skitterloom" => &["Spindle", "Arachnette", "Bobbin", "Selvedge", "Twill", "Hem", "Knit", "Purl"],
        "boneclerk" => &["Footnote", "Ibid", "Marginus", "Appendix", "Quillon", "Errata", "Ditto", "Inkwell"],
        "mirebelly" => &["Burp", "Gulpa", "Marsha", "Bubba", "Reedy", "Croakley", "Puddle", "Sumpy"],
        "hexcrow" => &["Morgana", "Kragh", "Corvina", "Ravn", "Omen", "Caw-Caw", "Pinfeather", "Edgar"],
        "ironhusk" => &["Sir Nobody", "Clank", "Vacancy", "Hollis", "Rusty", "Clatter", "Echo", "Tin Otto"],
        "candlewraith" => &["Wax", "Tallow", "Drip", "Snuffa", "Beeswaxine", "Flicker", "Stearin", "Taper"],
        "anvilhorn" => &["Ramsey", "Clang", "Smedley", "Hammond", "Billy Goatling", "Temper", "Forgeborg", "Brunhilde"],
        "coilmaw" => &["Wriggles", "Petal", "Noodle", "Loop", "Diggory", "Slinky", "Coilette", "Spaghetta"],
        "chestnapper" => &["Coffer", "Latch", "Hinge", "Trunkle", "Casket", "Snap", "Till", "Penny"],
        "boneguard" => &["Rattle", "Ulna", "Femur", "Ribby", "Tibia", "Skully", "Marrow", "Knuckles"],
        "graveknight" => &["Sir Mort", "Dame Dolor", "Grimwald", "Lord Pallor", "Mortimer", "Coffinne", "Sir Shroud", "Epitaph"],
        "gloop" => &["Blob", "Wobble", "Ooze", "Jello", "Plop", "Goober", "Slurp", "Pudding"],
        "cinderhound" => &["Rex-Max-Fido", "Bif-Baf-Buf", "Sit-Stay-No", "Ash-Char-Coal", "Rip-Rap-Rup", "Salt-Pepper-Bob"],
        "goblin" => &["Snik", "Snatch", "Gribble", "Nabs", "Pilfer", "Oddment", "Grabbe", "Swindle", "Fingers", "Itch"],
        "kobold" => &["Sprocket", "Cog", "Boing", "Ratchet", "Fuse", "Twang", "Gizmo", "Springs"],
        "hollowregent" => &["His Emptiness", "Oberon the Vacant", "The Antlered One", "Her Absence"],
        "levyman" => &["Tim", "Osric", "Pelle", "Wat", "Hob", "Jens", "Poor Tom", "Anders", "Gib", "Little Ulf"],
        "oathguard" => &["Sir Upright", "Dame Valora", "Sir Percifer", "Sir Oakley", "Dame Brisk", "Sir Stalwart"],
        "stormreaver" => &["Ulfhild", "Bjarke", "Torunn", "Snorre", "Gudrun", "Ragnbold", "Harald Haste"],
        "greenwarden" => &["Fern", "Willow", "Robin Oddshot", "Ashlyn", "Bracken", "Sorrel"],
        "starscribe" => &["Astrolabius", "Orion Oldbeard", "Tycho", "Celestine", "Nimbus", "Professor Comet"],
        "dawnpriest" => &["Father Bun", "Brother Dawn", "Abbot Jolly", "Sister Sunny", "Friar Crumpet"],
        "lockfinger" => &["Nobody Special", "Quiet Kit", "Shh", "Picksie", "Lady Lightfinger", "Mister Black"],
        "powderbeard" => &["Boomund", "Fizz", "Kaboomli", "Dynna Mite", "Short Fuse", "Borin Bang"],
        "bellfist" => &["Master Dong", "Ding", "Sister Chime", "Brother Knell", "Old Peal"],
        "boltwright" => &["Tinkerbolt", "Gearhart", "Widget", "Ada Ratchet", "Crankshaw"],
        "horncaller" => &["Toot", "Blarence", "Fanfara", "Brassica", "Tutte", "Loud Lars"],
        "lionmarshal" => &["Leonhard the Lion", "Marshal Mane", "Lady Leonora", "Goldpaw"],
        _ => &["Somebody", "Whatsit", "Thingummy"],
    }
}

/// Names that mean something are Danish in Danish; the others are the same everywhere.
const DANISH: [(&str, &str); 53] = [
    ("Nobody Special", "Ingen Særlig"),
    ("Friar Crumpet", "Munken Kringle"),
    ("Father Bun", "Fader Bolle"),
    ("Brother Dawn", "Broder Daggry"),
    ("Abbot Jolly", "Abbed Munter"),
    ("Sister Sunny", "Søster Solskin"),
    ("Quiet Kit", "Stille Kit"),
    ("Shh", "Tys"),
    ("Lady Lightfinger", "Lady Langfinger"),
    ("Mister Black", "Hr. Sort"),
    ("Sir Nobody", "Ridder Ingen"),
    ("Sir Upright", "Ridder Retskaffen"),
    ("Dame Valora", "Fru Valora"),
    ("Sir Percifer", "Ridder Percifer"),
    ("Sir Oakley", "Ridder Egeløv"),
    ("Dame Brisk", "Fru Rask"),
    ("Sir Stalwart", "Ridder Standhaft"),
    ("Poor Tom", "Stakkels Tom"),
    ("Little Ulf", "Lille Ulf"),
    ("Robin Oddshot", "Robin Skævskud"),
    ("Orion Oldbeard", "Orion Gråskæg"),
    ("Professor Comet", "Professor Komet"),
    ("Short Fuse", "Kort Lunte"),
    ("Master Dong", "Mester Dong"),
    ("Sister Chime", "Søster Klang"),
    ("Brother Knell", "Broder Bimbam"),
    ("Old Peal", "Gamle Bimmel"),
    ("Ada Ratchet", "Ada Skralde"),
    ("Loud Lars", "Høje Lars"),
    ("Leonhard the Lion", "Leonhard Løve"),
    ("Marshal Mane", "Marskal Manke"),
    ("Goldpaw", "Guldpote"),
    ("His Emptiness", "Hans Tomhed"),
    ("Oberon the Vacant", "Oberon den Tomme"),
    ("The Antlered One", "Den med Geviret"),
    ("Her Absence", "Hendes Fravær"),
    ("Sir Mort", "Ridder Mort"),
    ("Dame Dolor", "Fru Dolor"),
    ("Lord Pallor", "Lord Bleg"),
    ("Sir Shroud", "Ridder Ligklæde"),
    ("Epitaph", "Gravskrift"),
    ("Sit-Stay-No", "Sit-Dæk-Nej"),
    ("Ash-Char-Coal", "Aske-Sod-Kul"),
    ("Salt-Pepper-Bob", "Salt-Peber-Bo"),
    ("Footnote", "Fodnote"),
    ("Appendix", "Bilag"),
    ("Inkwell", "Blækhus"),
    ("Fingers", "Fingre"),
    ("Itch", "Kløe"),
    ("Pudding", "Budding"),
    ("Rattle", "Rasle"),
    ("Penny", "Skilling"),
    ("Somebody", "Nogen"),
];

/// English and Danish.
const BYNAMES: [(&str, &str); 24] = [
    ("the Brave-ish", "den Næsten Modige"),
    ("the Damp", "den Fugtige"),
    ("the Punctual", "den Punktlige"),
    ("Three-Socks", "Tresok"),
    ("the Second", "den Anden"),
    ("the Loud", "den Højlydte"),
    ("of the Lower Stairs", "fra Kældertrappen"),
    ("the Unasked", "den Uopfordrede"),
    ("Crumbs", "Krumme"),
    ("the Polite", "den Høflige"),
    ("the Peckish", "den Småsultne"),
    ("the Early", "den Morgenfriske"),
    ("No-Refunds", "Ingen Bytteret"),
    ("the Slightly Cursed", "den Lidt Forbandede"),
    ("Porridge", "Havregrød"),
    ("the Tall for His Height", "den Høje af Sin Størrelse"),
    ("the Forgetful", "den Glemsomme"),
    ("Also", "Også"),
    ("the Overdue", "den Forsinkede"),
    ("Biscuit", "Småkage"),
    ("the Reasonable", "den Rimelige"),
    ("Left-Boot", "Venstrestøvle"),
    ("the Insured", "den Forsikrede"),
    ("the Third Cousin", "Halvfætteren"),
];

/// The name of a creature, from its kind (id of the roster) and seed. One in three has a byname, too.
pub fn name(kind: &str, seed: u32, lang: Lang) -> String {
    let first = first(kind);
    let mixed = seed.wrapping_mul(2_654_435_761) >> 8;
    let own = first[mixed as usize % first.len()];
    let own = match lang {
        Lang::Danish => DANISH.iter().find(|n| n.0 == own).map_or(own, |n| n.1),
        Lang::English => own,
    };
    let more = mixed / 97;
    if !more.is_multiple_of(3) {
        return own.to_owned();
    }
    let by = BYNAMES[(more / 3) as usize % BYNAMES.len()];
    format!("{own} {}", if lang == Lang::Danish { by.1 } else { by.0 })
}
