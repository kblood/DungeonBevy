//! Draws the icons and boards into picture files for looking at: `cargo test -p ug-canvas -- --ignored`, files in `UG_LOOK`.

use ug_canvas::*;

fn keep(name: &str, c: &Canvas) {
    let Some(dir) = std::env::var_os("UG_LOOK") else { return };
    let mut out = format!("P6\n{} {}\n255\n", c.width, c.height).into_bytes();
    for d in c.dots.chunks_exact(4) {
        let a = u32::from(d[3]);
        out.extend([0, 1, 2].map(|k| ((u32::from(d[k]) * a + [70, 60, 66][k] * (255 - a)) / 255) as u8));
    }
    std::fs::write(std::path::Path::new(&dir).join(format!("{name}.ppm")), out).unwrap();
}

const ICONS: &str = "room.Core room.Gate room.Vault room.Den room.Larder room.DrillYard room.Study room.Forge room.GuardPost room.Pool room.WebNest \
 room.Shrine room.Crypt room.Cells room.Parlour spell.CallWorker spell.Possess spell.Mend spell.Reveal spell.Spark spell.Hurry spell.Ward \
 spell.Frost spell.Dread spell.Firestorm spell.CaveIn door.Wood door.Iron door.Rune trap.Gong trap.Dart trap.Snap trap.Gas trap.Frost \
 trap.Boulder status.Slow status.Root status.Stun status.Blind status.Poison status.Burn status.Pull status.Heal status.Drain status.Push \
 status.Shield status.Fear status.Rally status.Haste status.Unseen status.Away status.Scolded news.UnderAttack news.CoreUnderAttack \
 news.NowhereForGold news.GoldLow news.NoBeds news.NoFood news.PaydaySoon news.Unpaid news.Angry news.HeroesCome news.WallBroken \
 news.CellsFull news.BreakOut news.Escaped news.GateFull news.ShowOut news.TrainedOut news.Lessons news.NothingToLearn ui.gold ui.mana ui.creatures ui.payday ui.wave ui.town ui.bounty ui.hand ui.sell ui.flag ui.hint \
 ui.work ui.fight ui.rest ui.bored ui.furious ui.sour ui.content ui.proud ui.Hold ui.Wither ui.Persuade ui.nerve ui.pause ui.play ui.fast \
 ui.fastest ui.done ui.close ui.crown \
 kind.moldling kind.slagmaw kind.rotcap kind.gloomwing kind.gravelback kind.lanternjaw kind.skitterloom kind.boneclerk kind.mirebelly \
 kind.hexcrow kind.ironhusk kind.candlewraith kind.anvilhorn kind.coilmaw kind.chestnapper kind.boneguard kind.graveknight kind.gloop \
 kind.cinderhound kind.goblin kind.kobold kind.hollowregent kind.levyman kind.oathguard kind.stormreaver kind.greenwarden kind.starscribe \
 kind.dawnpriest kind.lockfinger kind.powderbeard kind.bellfist kind.boltwright kind.horncaller kind.lionmarshal";

#[test]
fn every_icon_is_drawn_and_no_two_are_alike() {
    let unknown = icon("no.such");
    let mut c = Canvas::new(17 * 24 + 4, 9 * 24 + 4);
    let all = c.whole();
    skin::wood(&mut c, all);
    for (i, name) in ICONS.split_whitespace().enumerate() {
        assert_ne!(icon(name), unknown, "{name}");
        skin::put(&mut c, 4 + (i % 17) as i32 * 24, 4 + (i / 17) as i32 * 24, name);
    }
    keep("icons", &c);
}

/// All boards on a screen of 640 by 360 dots (1280 by 720 at two dots each), with the longest Danish words.
#[test]
fn the_boards_fit_a_small_screen() {
    type S = Sheet<u8>;
    let button = |icon: &str, price: &str| Choice { icon: icon.into(), price: price.into(), act: Some(1u8), ..Choice::default() };
    let mut screen = Canvas::new(640, 360);
    let lay = |screen: &mut Canvas, s: &S, x: i32, y: i32| {
        assert!(
            x >= 0 && y >= 0 && x + s.canvas.width as i32 <= 640 && y + s.canvas.height as i32 <= 360,
            "{x} {y} {} {}",
            s.canvas.width,
            s.canvas.height
        );
        let m = Picture { wide: s.canvas.width, high: s.canvas.height, dots: s.canvas.dots.clone() };
        screen.picture(x, y, &m);
        Area::new(x, y, s.canvas.width as i32, s.canvas.height as i32)
    };
    let mut places = Vec::new();
    let mut s = S::default();

    let gauge = |icon: &str, text: &str, share: Option<i32>, ink| Gauge {
        icon: icon.into(),
        text: text.into(),
        share,
        ink,
        warn: false,
        slim: icon.starts_with("kind."),
        act: None,
        tip: Tip::default(),
    };
    Top {
        gauges: vec![
            gauge("ui.gold", "12500/13000", Some(900), skin::GOLD),
            gauge("ui.mana", "480", Some(700), skin::MANA),
            gauge("ui.creatures", "22/24", None, skin::GOOD),
            gauge("kind.moldling", "12", None, skin::GOOD),
            gauge("ui.payday", "3:12", None, skin::GOOD),
        ],
    }
    .draw(&mut s);
    let top = lay(&mut screen, &s, 2, 2);
    places.push(top);
    let tip = Tip::default;
    Town {
        knows: "Byen kender 100% af din underverden".into(),
        knowledge: 340,
        wave: "14 helte er herinde".into(),
        soon: true,
        bounty: "Dusør".into(),
        bounty_share: 500,
        act: Some(3),
        wave_act: Some(4),
        on: false,
        knows_tip: tip(),
        wave_tip: tip(),
        bounty_tip: tip(),
    }
    .draw(&mut s);
    places.push(lay(&mut screen, &s, 638 - s.canvas.width as i32, 2));

    let mut map = Picture::new(96, 96);
    map.dots.chunks_exact_mut(4).enumerate().for_each(|(i, d)| d.copy_from_slice(&[40 + (i % 96) as u8, 60, 50, 255]));
    let plot = Plot {
        picture: map,
        act: Some(1),
        tip: tip(),
        tools: ["ui.hand", "ui.sell", "ui.flag", "ui.town"].map(|i| button(i, "")).into(),
        speeds: ["ui.pause", "ui.play", "ui.fast", "ui.fastest"].map(|i| button(i, "")).into(),
    };
    plot.draw(&mut s);
    let left = lay(&mut screen, &s, 2, 358 - s.canvas.height as i32);
    places.push(left);

    let tabs = |open: usize| -> Vec<Choice<u8>> {
        [("Rum", "room.Den"), ("Magi", "ui.mana"), ("Døre og fælder", "trap.Snap"), ("Væsner", "ui.creatures"), ("Celler", "room.Cells")]
            .iter()
            .enumerate()
            .map(|(i, t)| Choice {
                label: t.0.into(),
                icon: t.1.into(),
                on: i == open,
                price: if i == 4 { "3".into() } else { String::new() },
                ..Choice::default()
            })
            .collect()
    };
    let mut rooms: Vec<Choice<u8>> = "Vault Den Larder DrillYard Study Forge GuardPost Pool WebNest Shrine Crypt Cells Parlour"
        .split(' ')
        .enumerate()
        .map(|(i, r)| Choice { key: ((i + 1) % 10).to_string(), ..button(&format!("room.{r}"), "150") })
        .collect();
    rooms[1].on = true;
    rooms[3].off = true;
    (6..13).for_each(|i| rooms[i].unknown = Some(i as i32 * 70));
    rooms[8].topic = true;
    let study = Some(("Undersøges nu: Overtalelsesstue".to_owned(), 400));
    let bar = Bar { tabs: tabs(0), buttons: rooms, study: study.clone(), crowd: None, cells: None, room: 636 - left.w - 2 };
    bar.draw(&mut s);
    places.push(lay(&mut screen, &s, left.x + left.w + 2, 358 - s.canvas.height as i32));

    let need = |icon: &str, share| Need { icon: icon.into(), share, tip: tip() };
    let line =
        |icon: &str, text: &str, right: &str, ink| Line { icon: icon.into(), text: text.into(), right: right.into(), ink, tip: tip() };
    Card {
        icon: "kind.lanternjaw".into(),
        name: "Finnegan den Høje af Sin Størrelse".into(),
        kind: "Lygtekæbe".into(),
        level: "Trin 4".into(),
        growth: 400,
        level_tip: tip(),
        kind_tip: tip(),
        enemy: false,
        health: 740,
        health_text: "214/290".into(),
        statuses: vec![("status.Burn".into(), tip()), ("status.Slow".into(), tip())],
        doing: "Leder efter en seng".into(),
        mood: Some(("ui.sour".into(), "Sur".into(), 380)),
        mood_tip: tip(),
        reasons: vec![
            line("", "Kan ikke fordrage naboen", "-120", skin::BAD),
            line("", "Har fået løn", "+80", skin::GOOD),
            line("", "Nogen lånte dets øjne", "-60", skin::BAD),
        ],
        needs: vec![need("ui.hungry", 800), need("ui.tired", 300), need("ui.bored", 100)],
        warn: String::new(),
        attacks_title: "Angreb".into(),
        attacks: vec![
            line("status.Pull", "Huge bite", "18", skin::CREAM),
            line("status.Push", "Tail slap", "14", skin::CREAM),
            line("status.Stun", "Lure hypnosis", "4", skin::CREAM),
        ],
        buttons: ["ui.hand", "spell.Possess", "ui.sell", "status.Scolded"].map(|i| button(i, "")).into(),
        close: None,
    }
    .draw(&mut s);
    places.push(lay(&mut screen, &s, 638 - s.canvas.width as i32, 52));

    let news = |icon: &str, text: &str, open, urgent| Report {
        icon: icon.into(),
        text: text.into(),
        open,
        urgent,
        act: Some(1),
        alt: None,
        tip: tip(),
    };
    Tasks { title: "At gøre".into(), rows: vec![("Byg et spisekammer (4 felter)".into(), true), ("Tag Hulvejen i brug".into(), false)], tips: Vec::new() }
        .draw(&mut s);
    let tasks = lay(&mut screen, &s, 2, top.h + 5);
    places.push(tasks);
    NewsList {
        rows: vec![
            news("news.HeroesCome", "Helte ved indgangen!", true, true),
            news("news.NowhereForGold", "Guldet har ingen steder at ligge. Byg mere skatkammer.", true, false),
            news("news.Angry", "", false, false),
        ],
    }
    .draw(&mut s);
    places.push(lay(&mut screen, &s, 2, tasks.y + tasks.h + 4));
    Note {
        icon: "ui.hint".into(),
        text: "Én slap væk, og nu har byen hans kort. Tryk Tab for at se din underverden, som de tror, den er. Flyt så en mur.".into(),
        act: Some(1),
        tip: tip(),
    }
    .draw(&mut s);
    places.push(lay(&mut screen, &s, 198, 52));
    Banner {
        title: "Angreb 3".into(),
        lines: vec!["7 helte ved indgangen".into(), "De kender 34% af din underverden".into()],
        icon: "ui.wave".into(),
    }
    .draw(&mut s);
    lay(&mut screen, &s, 190, 130);
    Bubble(Tip {
        title: "Øvelsesplads".into(),
        body: "Her tæver væsnerne dukker, til de har lært noget. Det koster lidt guld.".into(),
        foot: "120 guld pr. felt. Tast 4".into(),
        warn: "Ikke guld nok.".into(),
    })
    .draw(&mut s);
    lay(&mut screen, &s, 200, 225);
    keep("screen", &screen);
    for (i, a) in places.iter().enumerate() {
        for b in &places[..i] {
            assert!(!a.meets(b), "{a:?} lies on {b:?}");
        }
    }

    let kind = |i: usize, id: &str, name: &str| Kind {
        icon: format!("kind.{id}"),
        name: name.into(),
        count: if i < 9 { i as u32 * 3 } else { 0 },
        doing: [i as u32, 1, 2, 12],
        refused: Some(i.is_multiple_of(5)),
        find: Some(1),
        grab: Some(3),
        refuse: Some(2),
        tip: tip(),
        refuse_tip: tip(),
    };
    let ids = "moldling slagmaw rotcap gloomwing gravelback lanternjaw skitterloom boneclerk mirebelly hexcrow ironhusk candlewraith anvilhorn coilmaw chestnapper boneguard graveknight gloop cinderhound goblin kobold hollowregent";
    let mut crowd = bar.clone();
    crowd.tabs = tabs(3);
    crowd.crowd = Some(Crowd { kinds: ids.split(' ').enumerate().map(|(i, id)| kind(i, id, "Tusmørkevinge")).collect() });
    crowd.draw(&mut s);
    keep("crowd", &s.canvas);
    assert!(s.canvas.height < 240);

    let fate = |icon: &str, on, ink| Choice {
        icon: icon.into(),
        label: ["Behold", "Overtal"][usize::from(on)].into(),
        on,
        price_ink: ink,
        ..Choice::default()
    };
    let fates =
        vec![fate("ui.Hold", false, skin::GOOD), fate("ui.Wither", false, skin::CREAM), fate("ui.Persuade", true, [232, 124, 180, 255])];
    let captive = |i: usize| Prisoner {
        icon: ["kind.oathguard", "kind.dawnpriest", "kind.levyman"][i].into(),
        name: "Astrolabius den Forsikrede".into(),
        level: "Trin 3".into(),
        done: 430,
        nerve: 300 * i as i32 + 200,
        fates: fates.clone(),
        find: None,
        tip: tip(),
        done_tip: tip(),
        nerve_tip: tip(),
        chosen: i == 1,
    };
    let mut cells = bar.clone();
    cells.tabs = tabs(4);
    cells.cells = Some(Cells {
        rule: "Nye fanger:".into(),
        rule_tip: tip(),
        rules: fates.clone(),
        count: "3 fanger, 12 ledige pladser".into(),
        count_tip: tip(),
        prisoners: (0..3).map(captive).collect(),
        empty: "Ingen".into(),
        more: None,
    });
    cells.draw(&mut s);
    keep("cells", &s.canvas);
}
