//! The campaign: names, stories and tasks of the levels.

use crate::Words;

pub(crate) const WORDS: Words = &[
    ("difficulty.Easy", "Gentle", "Blid"),
    ("difficulty.Easy.about", "More gold, fewer heroes, longer between them.", "Mere guld, færre helte og længere imellem dem."),
    ("difficulty.Normal", "Fair", "Rimelig"),
    ("difficulty.Normal.about", "As it was meant.", "Som det var tænkt."),
    ("difficulty.Hard", "Grim", "Barsk"),
    ("difficulty.Hard.about", "Less gold. More heroes, better ones, and sooner.", "Mindre guld. Flere helte, bedre helte, og de kommer før."),
    ("card.asleep", "Asleep. Will join whoever finds it.", "Sover. Slutter sig til den, der finder den."),
    ("level.cellar", "The brewery cellar", "Bryggerkælderen"),
    (
        "level.cellar.about",
        "The first dig: a floor, a bed, a meal, and three small raids to try them on.",
        "Det første spadestik: et gulv, en seng, et måltid og tre små angreb at prøve det af på.",
    ),
    ("level.whisper", "The painted vault", "Det malede skatkammer"),
    (
        "level.whisper.about",
        "The town must hear of a treasure that isn't there. Let the right man get home, and nobody else.",
        "Byen skal høre om en skat, der ikke findes. Lad den rigtige mand slippe hjem, og kun ham.",
    ),
    ("level.bones", "Ten chairs", "Ti stole"),
    (
        "level.bones.about",
        "An old jail stands empty, and ten boneguards are on order. The town delivers the bones.",
        "Et gammelt fængsel står tomt, og der er bestilt ti knoglevagter. Knoglerne leverer byen selv.",
    ),
    ("level.duel", "The duel", "Tvekampen"),
    (
        "level.duel.about",
        "Two dungeons in opposite corners and an old hall between them. The last Ember wins.",
        "To underverdener i hver sit hjørne og en gammel hal imellem. Den sidste Glød vinder.",
    ),
    ("level.corners", "Four corners", "Fire hjørner"),
    (
        "level.corners.about",
        "Four dungeons, one in each corner of one land, and a hall between where heroes come up. The last Ember standing wins.",
        "Fire underverdener, et i hvert hjørne af samme land, med en hal midt imellem. Den sidste Glød, der står, vinder.",
    ),
    (
        "hint.goal.last",
        "This is the last wave to beat, and it is on its way. Hold your gates together, and the land is yours.",
        "Dette er den sidste bølge, der skal slås, og den er på vej. Hold jeres porte sammen, så er landet jeres.",
    ),
    (
        "hint.goal.left",
        "Not yet. Waves are still to be beaten, and the heroes who linger in your halls count too.",
        "Ikke endnu. Der er stadig bølger at slå, og helte, der hænger i jeres haller, tæller også med.",
    ),
    ("level.siege", "The marshal's drum", "Marskallens tromme"),
    (
        "level.siege.about",
        "The last one. Two gates, a river, a fire full of gems, and a marshal who has written ahead.",
        "Den sidste. To Hulveje, en flod, en ild fuld af ædelsten og en marskal, der har skrevet i forvejen.",
    ),
    (
        "hint.find.sleeper",
        "Somebody was asleep in there. It yawns, looks at you, and asks when supper is. It is yours now.",
        "Der lå nogen og sov derinde. Den gaber, ser på dig og spørger, hvornår der er mad. Nu er den din.",
    ),
    (
        "hint.raid.home",
        "Their captain got out alive! He is gathering people for another try. Shut the way out behind him next time.",
        "Deres anfører slap levende ud! Nu samler han folk til et nyt forsøg. Luk vejen ud bag ham næste gang.",
    ),
    (
        "hint.cellar.welcome",
        "This used to be a brewery cellar. The fire is the Ember: when it goes out, so do you. Hold the left button and draw over earth: your moldlings dig there.",
        "Her var engang en bryggerkælder. Ilden er Gløden: går den ud, gør du også. Hold venstre knap nede, og træk hen over jord. Dér graver dine muldlinger.",
    ),
    (
        "hint.cellar.hand",
        "They train by themselves. If a fight breaks out, pick creatures up with a click and drop them where you want them. Study is new below: it finds out the rest.",
        "De øver sig selv. Bliver der slagsmål, så løft væsnerne op med et klik, og slip dem, hvor du vil have dem. Studerekammeret er nyt forneden. Det finder på resten.",
    ),
    (
        "hint.cellar.last",
        "Two down. The third raid is the last, and it has read a book about dungeons. Fill the beds and the bellies.",
        "To klaret. Det tredje angreb er det sidste, og de har læst en bog om underverdener. Fyld senge og maver.",
    ),
    (
        "hint.meadow.hello",
        "A meadow, some cows, and a town with more heroes than work. You know how it is done by now. They will come eight times.",
        "En eng, nogle køer og en by med flere helte end arbejde. Du ved, hvordan man gør. De kommer otte gange.",
    ),
    (
        "hint.meadow.deserter",
        "There is an oathguard at the Hollow Way with his bag packed. Eleven years of porridge, he says. He is on your side now.",
        "Der står en edsridder ved Hulvejen med pakket taske. Elleve års havregrød, siger han. Nu er han på din side.",
    ),
    (
        "hint.meadow.five",
        "The town has raised a tax for new swords. The people up there are very cross with you, and they don't even know your name.",
        "Byen har opkrævet en skat til nye sværd. Folk deroppe er meget vrede på dig, og de kender ikke engang dit navn.",
    ),
    (
        "hint.meadow.last",
        "One more. They bring the lot this time, and packed lunches. Heal the wounded, and shut what can be shut.",
        "Én gang til. Denne gang tager de alle med, og madpakker. Læg de sårede i seng, og luk alt, hvad der kan lukkes.",
    ),
    (
        "hint.rival.noise",
        "A letter from the neighbour: your moldlings make a noise at night. It is always night down here, he adds.",
        "Et brev fra naboen: dine muldlinger støjer om natten. Det er altid nat hernede, tilføjer han.",
    ),
    (
        "hint.rival.cake",
        "The neighbour has sent a cake. The goblin who tasted it is still smiling, but he can't stop. No more cake.",
        "Naboen har sendt en kage. Gnavtrolden, der smagte på den, smiler stadig, men han kan ikke holde op. Ikke mere kage.",
    ),
    (
        "hint.rival.quits",
        "A coilmaw has left the neighbour's service. He pays in buttons, it says. It would like a bed with you.",
        "Et ringgab har sagt op hos naboen. Han betaler med knapper, siger det. Det vil gerne have en seng hos dig.",
    ),
    (
        "hint.rival.sorry",
        "Somebody is hitting your Ember. If it is the neighbour, it is not about the noise any more.",
        "Nogen slår på din Glød. Er det naboen, handler det ikke længere om støjen.",
    ),
    (
        "hint.whisper.hall",
        "Look east: across the river stands a hall with a vault in it, heaped with painted plaster. The town must hear of it.",
        "Se mod øst: på den anden side af floden ligger en sal med et skatkammer fuldt af malet gips. Det skal byen høre om.",
    ),
    (
        "hint.whisper.plan",
        "A hero who gets home takes with him all he has seen. Let one go who saw the painted vault. Stop everybody who has seen the Ember.",
        "En helt, der slipper hjem, tager alt det med, han har set. Lad én gå, som har set det malede skatkammer. Stop alle, der har set Gløden.",
    ),
    (
        "hint.whisper.walls",
        "Keep your own rooms west of the river, and leave the earth between closed. Tab shows what the town believes right now.",
        "Hold dine egne rum vest for floden, og lad jorden imellem være lukket. Tab viser, hvad byen tror lige nu.",
    ),
    (
        "hint.whisper.come",
        "Scouts on the stairs. Do nothing, for once. Let them look, and let one of them walk home whistling.",
        "Spejdere på trappen. Gør for en gangs skyld ingenting. Lad dem kigge, og lad en af dem gå fløjtende hjem.",
    ),
    (
        "hint.whisper.fooled",
        "They have swallowed it! A captain is on his way to fetch the painted gold. Dig to the hall, and take him by the stairs. He must not get home.",
        "De har slugt den! En anfører er på vej for at hente det malede guld. Grav hen til salen, og tag ham ved trappen. Han må ikke komme hjem.",
    ),
    (
        "hint.whisper.known",
        "Somebody has told them where the Ember is. So much for the plan. Their best people are coming: beat the captain, and it may still do.",
        "Nogen har fortalt dem, hvor Gløden er. Så meget for den plan. Deres bedste folk er på vej. Slå anføreren, så kan det gå endda.",
    ),
    (
        "hint.whisper.angry",
        "The captain had paint on his gloves, and the town has seen it. Now they come for the real thing. Shut your doors: they will dig for the Ember.",
        "Anføreren havde maling på handskerne, og det har byen set. Nu kommer de efter det ægte. Luk dørene: de vil grave efter Gløden.",
    ),
    (
        "hint.bones.order",
        "The Bone Clerk has ten chairs and nobody to sit in them. He wants ten boneguards on their feet at once. A prisoner left alone with his thoughts makes one; so does a grave in a crypt.",
        "Knogleskriveren har ti stole og ingen til at sidde på dem. Han vil have ti knoglevagter på benene på én gang. Man kan lave dem af fanger, der er alene med deres tanker, eller af en grav i en krypt.",
    ),
    (
        "hint.bones.jail",
        "The last keeper left his jail and his crypt behind, east of you, on the road the heroes take. Dig to it, and claim it before they come.",
        "Den forrige hersker har efterladt sit fængsel og sin krypt øst for dig, på den vej heltene kommer. Grav hen til det, og indtag det, før de er her.",
    ),
    (
        "hint.bones.wither",
        "A guest for the clerk! Open Cells below and choose Wither. The bigger the cells, the more can wait at once.",
        "En gæst til skriveren! Åbn Celler forneden, og vælg Visn. Jo større celler, jo flere kan vente ad gangen.",
    ),
    (
        "hint.bones.first",
        "The first one is up and asks where he is to stand. Nine to go. They cost no beds and no food, only patience.",
        "Den første er oppe og spørger, hvor han skal stå. Ni tilbage. De koster hverken senge eller mad, kun tålmodighed.",
    ),
    (
        "hint.bones.half",
        "Five chairs taken, and the town has counted its missing. A priest is coming with friends to fetch them home.",
        "Fem stole er taget, og byen har talt efter, hvem der mangler. En præst er på vej med venner for at hente dem hjem.",
    ),
    ("hint.bones.last", "One chair left. The clerk has begun to polish it.", "Én stol tilbage. Skriveren er begyndt at pudse den."),
    (
        "hint.siege.letter",
        "A letter from the Lion Marshal: he comes with the sixth raid, brings a drum, and asks you to have the Ember ready.",
        "Et brev fra løvemarskallen: han kommer med det sjette angreb, har tromme med og beder dig have Gløden klar.",
    ),
    (
        "hint.siege.gates",
        "There are two Hollow Ways here, one west and one east. Two gates, twice the guests. Take both.",
        "Her er to Hulveje, en mod vest og en mod øst. To porte giver dobbelt så mange gæster. Tag dem begge.",
    ),
    (
        "hint.siege.toll",
        "The north-west has an old toll house. Its watch has gone, its traps have not, and something sleeps behind them.",
        "Mod nordvest ligger et gammelt toldhus. Vagterne er væk, men det er fælderne ikke, og der sover noget bag dem.",
    ),
    (
        "hint.siege.stairs",
        "A knock from the south-east. There are back stairs, and sappers are coming down them!",
        "Det banker fra sydøst. Der er en bagtrappe, og der kommer sappører ned ad den!",
    ),
    (
        "hint.siege.marshal",
        "You can hear the drum. The marshal is next. Beat him, and the town has nobody left who can read a map.",
        "Man kan høre trommen. Marskallen er den næste. Slå ham, så har byen ingen tilbage, der kan læse et kort.",
    ),
    ("task.yard", "Build a drill yard (4 tiles)", "Byg en øvelsesplads (4 felter)"),
    ("task.whisper.told", "Let one get home who saw the painted vault", "Lad én slippe hjem, som har set det malede skatkammer"),
    ("task.whisper.captain", "Beat the captain who comes for it", "Slå anføreren, der kommer efter det"),
    ("task.whisper.angry", "Beat those who come for the real gold", "Slå dem, der kommer efter det ægte guld"),
    ("task.bones.first", "Let a prisoner wither into a boneguard", "Lad en fange visne til knoglevagt"),
    ("task.bones.half", "Have five boneguards", "Hav fem knoglevagter"),
    ("task.bones.priest", "Beat the priest who comes to fetch them", "Slå præsten, der vil hente dem hjem"),
    ("task.bones.all", "Have ten boneguards at the same time", "Hav ti knoglevagter på samme tid"),
    ("task.siege.gates", "Claim both Hollow Ways", "Tag begge Hulveje i brug"),
    ("task.siege.marshal", "Beat the Lion Marshal", "Slå løvemarskallen"),
];
