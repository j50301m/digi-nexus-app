//! §2-3-1-2 / §2-3-1-3 read the name PRINTED on the card, and the Japanese print is the one that
//! decides. Fourteen real cards answer differently under the two languages; each gets a test here,
//! and each reaches the engine the way a player would — `legal_actions` + `Action::Digivolve` where
//! the question is a digivolution line, `Engine::act` on the card that asks where the question is
//! an effect's name filter.
//!
//! The digivolve pairs are picked so the target's PRINTED line refuses the source on colour: the
//! name line is then the only way in, and the answer is the name comparison and nothing else. The
//! effect sites are picked so no trait half of the same sentence can mask the name half.
//!
//! Putting the English name AND the English needle the site really used back on the two cards
//! involved turns NINE of these red — that is the migration, restated as a test. THREE are
//! controls and stay green, each saying so in its own doc: the ACE line (「ガルルモン」 holds
//! 「ガルルモン」 in either language) and the two 「デクス」 ones (every site already spelled both
//! English needles, so the union answered the same).

use crate::cards::common::greedy_role_answer;
use crate::cards::*;
use crate::*;

// ---- shared harness ----------------------------------------------------------------------------

/// A board where `player 0` may digivolve: their Main phase, one instance on the field, one card in
/// hand.
fn board(source: &'static str, target: &'static str) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 5;
    g.next_iid = 50;
    g.players[0]
        .battle
        .push(Instance::new(1, vec![source.to_string()]));
    g.players[0].hand = vec![(target.to_string()).into()];
    g.players[0].deck = vec![(target.to_string()).into()]; // §8-1-3 draw
    g
}

/// Whether the engine offers "digivolve the hand card onto the field Digimon".
fn offers_digivolve(source: &'static CardDef, target: &'static CardDef) -> bool {
    let reg = Registry::new(vec![source, target]);
    let g = board(source.number, target.number);
    offered(&g, &reg)
}

fn offered(g: &Game, reg: &Registry) -> bool {
    crate::legal_actions(g, reg)
        .expect("board query settles")
        .iter()
        .any(|a| {
            matches!(
                a,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }
            )
        })
}

fn main_game(memory: i32) -> Game {
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = memory;
    g.next_iid = 50;
    g
}

fn inst(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

/// Answer every pause the default way, preferring `prefer` wherever it is on offer.
///
/// `prefer` is what makes the mutation bite: restoring the English comparison WIDENS an option list
/// with the card that should not be there, and this driver then picks it.
fn run(e: &mut Engine, mut r: StepResult, prefer: Iid) -> StepResult {
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 40 {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints.complete_order(selected, &[]).unwrap();
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }
        guard += 1;
        r = match e
            .decision()
            .expect("a pending decision")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChooseDigimon { options, .. } => {
                let pick = if options.contains(&prefer) {
                    prefer
                } else {
                    options.first().copied().unwrap_or(prefer)
                };
                e.answer_choice(Answer::Iids(vec![pick]))
            }
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                e.answer_choice(greedy_role_answer(&roles))
            }
            kind @ (DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. }) => {
                e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
            }
            DecisionKind::ChooseCards { options, min, .. } => {
                let take = options.len().min(usize::from(min).max(1));
                e.answer_choice(Answer::Indices((0..take).collect()))
            }
            DecisionKind::ChoosePendingEffect { options } => {
                e.answer_choice(Answer::Number(options.len() as i32))
            }
            _ => e.answer_choice(Answer::Bool(true)),
        };
    }
    r
}

// ---- 名称に「ガルルモン」を含む ----------------------------------------------------------------

/// BT21-078 WereGarurumon prints a purple Lv.4 line and 「名称に「ガルルモン」を含むLv.4」. Blue
/// KendoGarurumon fails the colour, so only the name line could let it in — and 「ガルムモン」 does
/// not hold 「ガルルモン」, where the English "KendoGarurumon" holds "Garurumon".
#[test]
fn kendogarurumon_is_not_a_garurumon_named_source() {
    assert!(
        !offers_digivolve(&card_bt4_027::CARD, &card_bt21_078::CARD),
        "BT4-027 ガルムモン does not hold 「ガルルモン」"
    );
    assert!(
        offers_digivolve(&card_bt1_036::CARD, &card_bt21_078::CARD),
        "BT1-036 ガルルモン does — the line is reachable, so the refusal above is the name"
    );
}

/// BT15-026 is the card the spec names, and its own printed line is Blue Lv.4 — which accepts blue
/// KendoGarurumon whatever the name line says, so the pair above carries the refusal. What THIS
/// pins is that BT15-026's name line exists and is a CONTAINS read: purple Garurumon passes the
/// colour nowhere else.
#[test]
fn the_were_garurumon_ace_line_reads_a_name_that_contains_garurumon() {
    assert!(
        offers_digivolve(&card_bt2_073::CARD, &card_bt15_026::CARD),
        "BT2-073 purple ガルルモン enters only through 名称に「ガルルモン」を含むLv.4"
    );
}

// ---- 名称に「グレイモン」を含む ----------------------------------------------------------------

/// BT14-076 SkullGreymon prints a purple Lv.4 line and 「名称に「グレイモン」を含むLv.4」. Red
/// BurningGreymon fails the colour; 「ヴリトラモン」 does not hold 「グレイモン」, where the English
/// "BurningGreymon" holds "Greymon".
#[test]
fn burninggreymon_is_not_a_greymon_named_source() {
    assert!(
        !offers_digivolve(&card_bt4_013::CARD, &card_bt14_076::CARD),
        "BT4-013 ヴリトラモン does not hold 「グレイモン」"
    );
    assert!(
        offers_digivolve(&card_bt2_057::CARD, &card_bt14_076::CARD),
        "BT2-057 グレイモン does"
    );
}

/// BT17-015 WarGreymon prints a red Lv.5 line and 「名称に「グレイモン」を含むLv.5」. Neither
/// 「ドルグレモン」 nor 「デクスドルグレモン」 holds 「グレイモン」; both English names hold "Greymon".
#[test]
fn dorugreymon_and_dexdorugreymon_are_not_greymon_named_sources() {
    assert!(
        !offers_digivolve(&card_bt13_072::CARD, &card_bt17_015::CARD),
        "BT13-072 ドルグレモン does not hold 「グレイモン」"
    );
    assert!(
        !offers_digivolve(&card_bt9_078::CARD, &card_bt17_015::CARD),
        "BT9-078 デクスドルグレモン does not hold 「グレイモン」"
    );
    assert!(
        offers_digivolve(&card_bt2_063::CARD, &card_bt17_015::CARD),
        "BT2-063 メタルグレイモン does"
    );
}

// ---- 名称に「ブイモン」を含む ------------------------------------------------------------------

/// BT11-112 Rina Shinomiya's `[On Play]` grants ＜Blocker＞ and ＜Evade＞ to one of your Digimon
/// 「名称に「ブイモン」か「ブイドラモン」を含む」. DemiVeemon is 「チビモン」 — the English
/// "DemiVeemon" holds "Veemon" and the Japanese holds nothing, so it must not be on offer.
///
/// §4-3-1: a Digi-Egg standing in the battle area IS a Digimon, so the only thing keeping it out of
/// the pick is its name. The ExVeemon beside it is there to prove the pick happens at all.
///
/// The assertion is on the OPTIONS the pause offers, not on where the grant landed: a DP-less
/// Digi-Egg is swept off the battle area at the next rules check (§17-1-3-2-1), so a keyword
/// assertion about it afterwards is true whatever the name read answered. The whole pool has
/// exactly one Veemon divergence and it is this egg, so there is no surviving Digimon to use
/// instead.
#[test]
fn demiveemon_is_not_offered_to_rina_shinomiya() {
    let reg = Registry::new(vec![
        &card_bt11_112::CARD,
        &card_bt2_002::CARD,
        &card_bt12_022::CARD,
    ]);
    let mut g = main_game(6);
    g.players[0].battle.push(inst(1, "BT2-002")); // チビモン
    g.players[0].battle.push(inst(2, "BT12-022")); // エクスブイモン
    g.players[0].hand = vec!["BT11-112".into()];
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    let mut offered: Option<Vec<Iid>> = None;
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 40 {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints.complete_order(selected, &[]).unwrap();
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }
        guard += 1;
        match e
            .decision()
            .expect("a pending decision")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChooseDigimon { options, .. } => {
                offered = Some(options);
                break;
            }
            _ => r = e.answer_choice(Answer::Bool(true)),
        }
    }
    assert_eq!(
        offered.expect("the [On Play] pick was raised"),
        vec![2],
        "only BT12-022 エクスブイモン holds 「ブイモン」 — BT2-002 チビモン does not, where the \
         English \"DemiVeemon\" holds \"Veemon\""
    );
}

// ---- §7-2 DigiXros material slots read a bare 「X」 as the card NAMED X ---------------------------

/// Each DigiXros slot of `host` as `(the slot's label, the hand cards it will take)`.
fn xros_slot_candidates(
    host: &'static CardDef,
    hand: &[&'static CardDef],
) -> Vec<(String, Vec<String>)> {
    let mut defs = vec![host];
    defs.extend(hand.iter().copied());
    let reg = Registry::new(defs);
    let mut g = main_game(12);
    g.players[0].hand = std::iter::once(host.number.to_string())
        .chain(hand.iter().map(|d| d.number.to_string()))
        .map(Into::into)
        .collect();
    let mut e = Engine::new(g, &reg);
    let mut r = e.act(Action::DigiXros {
        player: 0,
        hand_idx: 0,
        materials: Vec::new(),
    });
    let mut guard = 0;
    while r == StepResult::AwaitDecision && guard < 20 {
        if let Some(DecisionKind::OrderCards {
            constraints,
            selected,
            ..
        }) = e.decision().map(|d| &d.kind)
        {
            let order = constraints.complete_order(selected, &[]).unwrap();
            r = e.answer_choice(Answer::Indices(order));
            continue;
        }
        guard += 1;
        match e
            .decision()
            .expect("a pending decision")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChooseMaterials {
                options,
                requirements,
                constraints,
                ..
            } => {
                return requirements
                    .into_iter()
                    .enumerate()
                    .map(|(group, label)| {
                        let cards = constraints
                            .eligible
                            .iter()
                            .enumerate()
                            .filter(|(_, groups)| groups.contains(&group))
                            .filter_map(|(i, _)| options.get(i).cloned())
                            .collect();
                        let label = match label {
                            GroupLabel::Key(key) => serde_json::to_value(key)
                                .unwrap()
                                .as_str()
                                .unwrap()
                                .to_owned(),
                            GroupLabel::Text(text) => text.en.into_owned(),
                        };
                        (label, cards)
                    })
                    .collect();
            }
            _ => r = e.answer_choice(Answer::Bool(true)),
        }
    }
    Vec::new()
}

/// BT18-019's line reads 「キメラモン」×「ムゲンドラモン」 — a bare bracket, so it names the card
/// キメラモン and not every name holding it. マリンキメラモン is a different card, and its own
/// card type and level say nothing that would keep it out.
#[test]
fn marinkimeramon_does_not_fill_the_kimeramon_slot() {
    let slots = xros_slot_candidates(
        &card_bt18_019::CARD,
        &[
            &card_bt4_031::CARD,  // マリンキメラモン
            &card_bt18_073::CARD, // ムゲンドラモン
        ],
    );
    assert!(!slots.is_empty(), "the material pick was raised");
    assert!(
        !slots
            .iter()
            .any(|(_, cards)| cards.iter().any(|c| c == "BT4-031")),
        "the 「キメラモン」 slot takes the card named that, not a longer name holding it: {slots:?}"
    );
}

/// The control beside it: the card the line DOES name fills the slot.
#[test]
fn kimeramon_fills_the_kimeramon_slot() {
    let slots = xros_slot_candidates(
        &card_bt18_019::CARD,
        &[&card_bt18_015::CARD, &card_bt18_073::CARD],
    );
    assert!(
        slots
            .iter()
            .any(|(_, cards)| cards.iter().any(|c| c == "BT18-015")),
        "BT18-015 キメラモン is what the line names: {slots:?}"
    );
}

/// The same reading on a one-slot line: BT21-021 names 「シャウトモン」, and シャウトモンX4 is a
/// different card — a divergence the English pool never had either, because "ShoutmonX4" holds
/// "Shoutmon" too.
#[test]
fn shoutmon_x4_does_not_fill_the_shoutmon_slot() {
    let slots = xros_slot_candidates(&card_bt21_021::CARD, &[&card_bt19_010::CARD]);
    assert!(
        !slots
            .iter()
            .any(|(_, cards)| cards.iter().any(|c| c == "BT19-010")),
        "the 「シャウトモン」 slot takes the card named that: {slots:?}"
    );
}

// ---- 「インペリアルドラモン：ドラゴンモード」 (§2-3-1-2, the full-width colon) -------------------

/// AD1-024's special line names its source outright, and the name is the only way in: ST9-06 is a
/// Lv.6, and the printed standard line takes a Lv.5. The two prints spell the colon differently —
/// the Japanese face writes 「：」 where the English writes ": " — so the English needle the slot
/// used to hold named no card at all once the names became Japanese.
#[test]
fn imperialdramon_dragon_mode_reaches_fighter_modes_named_line() {
    assert!(
        offers_digivolve(&card_st9_06::CARD, &card_ad1_024::CARD),
        "ST9-06 インペリアルドラモン：ドラゴンモード is what AD1-024's line names"
    );
    assert!(
        !offers_digivolve(&card_bt17_077::CARD, &card_ad1_024::CARD),
        "BT17-077 インペリアルドラモン：パラディンモードACE is a different card — §2-3-1-2 is not \
         a substring read"
    );
}

// ---- 名称に「ドラモン」を含む ------------------------------------------------------------------

/// BT11-022 Dracomon's INHERITED box gains 1 memory when another of your Digimon
/// 「名称に「ドラモン」を含む」 is played. Indramon is 「インダラモン」 and carries no [Blue Flare]
/// trait, so neither half of that sentence reaches it — where the English "Indramon" holds "dramon".
#[test]
fn indramon_does_not_trigger_the_dracomon_play_reactor() {
    fn memory_after(played: &'static CardDef) -> i32 {
        let reg = Registry::new(vec![
            &card_bt11_022::CARD,
            &card_bt12_022::CARD,
            &card_ex5_009::CARD,
            &card_ex3_020::CARD,
        ]);
        let mut g = main_game(10);
        // ドラコモン buried, so its inherited box is the one reading the played card's name.
        g.players[0].battle.push(Instance::new(
            1,
            vec!["BT11-022".to_string(), "BT12-022".to_string()],
        ));
        g.players[0].hand = vec![(played.number.to_string()).into()];
        g.players[0].deck = vec!["BT11-022".into(); 6];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(run(&mut e, r, 1), StepResult::Idle);
        crate::memory_from(e.committed(), 0)
    }
    let plain = memory_after(&card_ex5_009::CARD);
    let named = memory_after(&card_ex3_020::CARD);
    assert_eq!(
        named - plain,
        1,
        "EX3-020 ウイングドラモン fires the reactor and EX5-009 インダラモン does not (both cost 7)"
    );
}

// ---- 名称に「チューモン」を含む ----------------------------------------------------------------

/// BT11-044 MetalEtemon's `[On Play]` plays revealed Digimon 「名称に「チューモン」/「スカモン」/
/// 「エテモン」を含む」 for free. 「シーチューモン」 holds 「チューモン」 as a substring, and the
/// official 言語統一ルール says it is nevertheless treated as NOT containing it (該当例 BT11-040
/// スカモン) — so a Japanese substring read is not the end of the question either.
///
/// The entry point is the real one: the card is played, its `[On Play]` reveals four, and
/// Xiquemon is the only revealed card the sentence could have named.
#[test]
fn xiquemon_is_not_a_chuumon_named_card() {
    let reg = Registry::new(vec![
        &card_bt11_044::CARD,
        &card_bt19_021::CARD,
        &card_bt12_022::CARD,
    ]);
    let mut g = main_game(15);
    g.players[0].hand = vec!["BT11-044".into()];
    // tail = top: Xiquemon first, then three cards the sentence does not name.
    g.players[0].deck = vec![
        "BT12-022".into(),
        "BT12-022".into(),
        "BT12-022".into(),
        "BT19-021".into(),
    ];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(run(&mut e, r, 1), StepResult::Idle);
    let c = e.committed();
    assert!(
        !c.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some("BT19-021")),
        "BT19-021 シーチューモン is treated as NOT holding 「チューモン」, so the free play \
         passed it over"
    );
    // The control beside it: the same sentence still reaches a card that really is named so.
    assert!(
        crate::card_def::name_contains(&card_bt11_040::CARD, "スカモン"),
        "BT11-040 スカモン is what the same sentence names"
    );
}

/// The other two Japanese rows of the official table, on the real cards and the real predicates.
/// Neither is reachable through its site's own entry point today, and the reason is the OTHER
/// half of the same sentence: BT5-098 asks for a YELLOW [Starmon] and every ベルスターモン
/// printing is purple; ST19-10's line and its DigiXros slot ask for a Lv.4 and both フレアモン
/// printings are Lv.5. The name half is what this asserts.
#[test]
fn beelstarmon_and_flaremon_are_not_the_names_those_sentences_hold() {
    assert!(
        !crate::card_def::name_contains(&card_st14_09::CARD, "スターモン"),
        "ST14-09 ベルスターモン is treated as NOT holding 「スターモン」 (該当例 BT5-098)"
    );
    assert!(
        !crate::card_def::name_contains(&card_ex7_059::CARD, "スターモン"),
        "EX7-059 ベルスターモンACE likewise — §2-3-1-4 takes the ACE off, and the table names \
         「ベルスターモンX抗体」 as the other excluded spelling"
    );
    assert!(
        crate::card_def::name_contains(&card_bt9_035::CARD, "スターモン"),
        "BT9-035 スターモン is what BT5-098 names"
    );
    assert!(
        !crate::card_def::name_contains(&card_bt25_017::CARD, "レアモン"),
        "BT25-017 フレアモン is treated as NOT holding 「レアモン」 (該当例 ST19-10)"
    );
    assert!(
        !crate::card_def::name_contains(&card_ex5_012::CARD, "レアモン"),
        "EX5-012 フレアモン likewise"
    );
}

// ---- 名称に「デクス」を含む --------------------------------------------------------------------

/// BT9-110 X Program may be used ignoring its colour requirement 「名称に「デクス」を含む自分の
/// デジモンがいる間」. It is the White Option in a board with no white at all, so whether the
/// engine offers `UseOption` IS the name read.
///
/// A CONTROL, not a divergence: 「デクス」 is one token where English is two, and every site in the
/// pool already spelled BOTH (`name_contains("デクス") || name_contains("デクス")`), so the union
/// answered the same as 「デクス」 on every card. This pins that the read exists and reaches all
/// four Digimon; the language cannot change this answer.
#[test]
fn every_dex_named_digimon_waives_x_programs_colour_requirement() {
    fn can_use(host: &'static CardDef) -> bool {
        let reg = Registry::new(vec![&card_bt9_110::CARD, host]);
        let mut g = main_game(10);
        g.players[0].battle.push(inst(1, host.number));
        g.players[0].hand = vec!["BT9-110".into()];
        crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .iter()
            .any(|a| {
                matches!(
                    a,
                    Action::UseOption {
                        player: 0,
                        hand_idx: 0
                    }
                )
            })
    }
    for host in [
        &card_bt20_082::CARD, // デクスモン (DeathXmon)
        &card_bt9_078::CARD,  // デクスドルグレモン (DexDoruGreymon)
        &card_bt9_075::CARD,  // デクスドルガモン (DexDorugamon)
        &card_bt9_081::CARD,  // デクスドルゴラモン (DexDorugoramon)
    ] {
        assert!(
            can_use(host),
            "{} holds 「デクス」, so the colour requirement is waived",
            host.name
        );
    }
    assert!(
        !can_use(&card_bt12_022::CARD),
        "エクスブイモン does not — the waiver is the name and nothing else"
    );
}

/// BT20-082 DeathXmon does not leave the battle area by paying 「自分のトラッシュから、名称に
/// 「デクス」を含むカード3枚」. The cards are CARDS, not Digimon, so the Option
/// 「デクスリューション！！」 pays it — which the colour waiver above cannot reach.
///
/// A CONTROL for the same reason as the waiver: the site spelled both English needles, so
/// "DeathXDigivolution!" paid it then too. This pins that the read is over CARDS.
#[test]
fn deathxdigivolution_pays_deathxmons_prevent() {
    /// An opponent Option that returns p0's iid 1 — an effect-caused leave.
    static BOUNCE: CardDef = CardDef {
        number: "T483-BNC",
        name: "バウンサー",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::ReturnToHand {
                        iid: ctx.game.test_reference(1),
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&card_bt20_082::CARD, &card_bt9_106::CARD, &BOUNCE]);
    let mut g = Game::new();
    g.turn = 1; // the opponent acts
    g.phase = Phase::Main;
    g.turn_count = 6;
    g.memory = -5;
    g.next_iid = 30;
    g.players[0].battle.push(inst(1, "BT20-082"));
    g.players[0].trash = vec!["BT9-106".into(), "BT9-106".into(), "BT9-106".into()];
    g.players[1].hand = vec!["T483-BNC".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::UseOption {
        player: 1,
        hand_idx: 0,
    });
    run(&mut e, r, 1);
    let c = e.committed();
    assert!(
        c.players[0].battle.iter().any(|i| i.iid == 1),
        "three 「デクスリューション！！」 in the trash pay the prevent, so DeathXmon stays"
    );
    assert_eq!(
        c.players[0].trash.len(),
        0,
        "and all three left the trash for the deck bottom"
    );
}

// ---- 名称に「ガオガモン」を含む ----------------------------------------------------------------

/// BT11-020 Gaomon's `[On Play]` adds a revealed Digimon 「名称に「ガオガモン」を含む」 to the
/// hand. The official English respelled the card Gaogamon → GaoGamon while the Japanese never
/// moved, so the English needle missed half its own family.
#[test]
fn gaogamon_is_added_by_gaomons_reveal() {
    let reg = Registry::new(vec![
        &card_bt11_020::CARD,
        &card_bt13_025::CARD,
        &card_bt12_022::CARD,
    ]);
    let mut g = main_game(6);
    g.players[0].hand = vec!["BT11-020".into()];
    // tail = top: GaoGamon first, then two cards the sentence does not name.
    g.players[0].deck = vec!["BT12-022".into(), "BT12-022".into(), "BT13-025".into()];
    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
    assert_eq!(run(&mut e, r, 1), StepResult::Idle);
    assert!(
        e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"BT13-025".to_string()),
        "BT13-025 GaoGamon is 「ガオガモン」 whichever way the English spelled it"
    );
}

// ---- 「ハックモン」 ----------------------------------------------------------------------------

/// BT23-013 Jesmon's `[Special Digivolution Condition]` 「相手に10000以上のデジモンがいる間、
/// 「ハックモン」:コスト5」 is a bare bracket — the card NAMED 「ハックモン」.
///
/// 完全同一名称: two different cards print that name, and the official rule makes them DIFFERENT
/// names — a referrer without the [Appmon] trait reaches only the ハックモン without it. Jesmon is
/// not an Appmon, so BT24-067 (the Appmon ハックモン) is not the card its line names, while
/// BT23-006 is. Both are Lv.3 and neither satisfies Jesmon's printed red Lv.5 line, so this
/// condition is the only way in either way.
#[test]
fn a_non_appmon_line_reaches_only_the_non_appmon_hackmon() {
    fn offers(source: &'static CardDef) -> bool {
        let reg = Registry::new(vec![&card_bt23_013::CARD, source, &card_bt20_082::CARD]);
        let mut g = main_game(10);
        g.players[0].battle.push(inst(1, source.number));
        g.players[0].hand = vec!["BT23-013".into()];
        g.players[0].deck = vec!["BT23-013".into()];
        g.players[1].battle.push(inst(10, "BT20-082")); // 15000 DP — the condition
        offered(&g, &reg)
    }
    assert!(
        offers(&card_bt23_006::CARD),
        "BT23-006 is the ハックモン a non-Appmon line names"
    );
    assert!(
        !offers(&card_bt24_067::CARD),
        "BT24-067 is the [Appmon] ハックモン — 完全同一名称 makes it a different name"
    );
    assert!(
        !offers(&card_bt13_025::CARD),
        "BT13-025 ガオガモン is not — the line is a name and nothing else"
    );
}

/// The official example for the second half of the rule: BT1-084's [When Digivolving] deletes
/// every opponent Digimon that SHARES A NAME with the chosen one, and choosing the non-[Appmon]
/// 「ハックモン」 must leave the [Appmon] one standing. The question has no third party — it is
/// the two cards' identities, not the asker's family.
#[test]
fn the_same_name_deletion_does_not_cross_families() {
    fn survivors(chosen: Iid) -> Vec<String> {
        let reg = Registry::new(vec![
            &card_bt1_084::CARD,
            &card_bt1_025::CARD,  // a red Lv.6 source for the printed line
            &card_bt23_006::CARD, // ハックモン, no [Appmon]
            &card_bt24_067::CARD, // ハックモン, [Appmon]
        ]);
        let mut g = main_game(8);
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT1-025".into()]));
        g.players[0].hand = vec!["BT1-084".into()];
        g.players[0].deck = vec!["BT1-084".into()];
        g.players[1].battle.push(inst(10, "BT23-006"));
        g.players[1].battle.push(inst(11, "BT24-067"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints.complete_order(selected, &[]).unwrap();
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }
            guard += 1;
            r = match e
                .decision()
                .expect("a pending decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&chosen) => {
                    e.answer_choice(Answer::Iids(vec![chosen]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        e.committed().players[1]
            .battle
            .iter()
            .filter_map(|i| i.stack_top())
            .cloned()
            .collect()
    }
    assert_eq!(
        survivors(10),
        vec!["BT24-067".to_string()],
        "choosing the non-[Appmon] ハックモン deletes only it — the [Appmon] one is a different \
         name"
    );
    assert_eq!(
        survivors(11),
        vec!["BT23-006".to_string()],
        "and the mirror: choosing the [Appmon] one leaves the other standing"
    );
}

/// (BT17-102, Q2901–Q2903): a top that "gains all names of its Lv≤3 digivolution cards"
/// answers to a name it does not print — and the identity of a GAINED name is the identity of the
/// card that prints it, not of the host holding it. BT17-102 グレイモン is no [Appmon]; with the
/// [Appmon] BT24-067 ハックモン underneath it, the 「ハックモン」 it answers to is the [Appmon] one.
#[test]
fn a_gained_name_keeps_the_family_of_the_card_that_prints_it() {
    // `under` is the Lv.3 card buried beneath the BT17-102 host, whose name it gains.
    fn survivors(under: &'static str, chosen: Iid) -> Vec<String> {
        let reg = Registry::new(vec![
            &card_bt1_084::CARD,
            &card_bt1_025::CARD, // a red Lv.6 source for the printed line
            &card_bt17_102::CARD,
            &card_bt23_006::CARD, // ハックモン, no [Appmon]
            &card_bt24_067::CARD, // ハックモン, [Appmon]
        ]);
        let mut g = main_game(8);
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT1-025".into()]));
        g.players[0].hand = vec!["BT1-084".into()];
        g.players[0].deck = vec!["BT1-084".into()];
        // iid 10 = the BT17-102 host standing on `under`; iid 11 = a bare ハックモン.
        g.players[1].battle.push(Instance::new(
            10,
            vec![under.to_string(), "BT17-102".into()],
        ));
        g.players[1].battle.push(inst(11, "BT23-006"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints.complete_order(selected, &[]).unwrap();
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }
            guard += 1;
            r = match e
                .decision()
                .expect("a pending decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&chosen) => {
                    e.answer_choice(Answer::Iids(vec![chosen]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        e.committed().players[1]
            .battle
            .iter()
            .filter_map(|i| i.stack_top())
            .cloned()
            .collect()
    }
    // The host's gained name is the [Appmon] one, so the non-[Appmon] ハックモン beside it does
    // NOT share a name with it.
    assert_eq!(
        survivors("BT24-067", 11),
        vec!["BT17-102".to_string()],
        "choosing the bare non-[Appmon] ハックモン leaves the host holding the [Appmon] name"
    );
    // The mirror: the same host over the non-[Appmon] ハックモン DOES share that name, so both go.
    assert!(
        survivors("BT23-006", 11).is_empty(),
        "with the non-[Appmon] name underneath, the host shares it and is deleted too"
    );
}

/// Q2901–Q2903: the grant gives the host ALL the names of its Lv≤3 digivolution cards, so a host
/// over BOTH ハックモン holds BOTH identities and shares a name with either one.
#[test]
fn a_host_over_both_families_answers_to_both_identities() {
    fn survivors(chosen: Iid) -> Vec<String> {
        let reg = Registry::new(vec![
            &card_bt1_084::CARD,
            &card_bt1_025::CARD,
            &card_bt17_102::CARD,
            &card_bt23_006::CARD,
            &card_bt24_067::CARD,
        ]);
        let mut g = main_game(8);
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT1-025".into()]));
        g.players[0].hand = vec!["BT1-084".into()];
        g.players[0].deck = vec!["BT1-084".into()];
        // The host sits over BOTH ハックモン printings.
        g.players[1].battle.push(Instance::new(
            10,
            vec!["BT24-067".into(), "BT23-006".into(), "BT17-102".into()],
        ));
        g.players[1].battle.push(inst(11, "BT23-006"));
        g.players[1].battle.push(inst(12, "BT24-067"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints.complete_order(selected, &[]).unwrap();
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }
            guard += 1;
            r = match e
                .decision()
                .expect("a pending decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&chosen) => {
                    e.answer_choice(Answer::Iids(vec![chosen]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        e.committed().players[1]
            .battle
            .iter()
            .filter_map(|i| i.stack_top())
            .cloned()
            .collect()
    }
    assert_eq!(
        survivors(11),
        vec!["BT24-067".to_string()],
        "the two-family host goes with the non-[Appmon] ハックモン it also answers to"
    );
    assert_eq!(
        survivors(12),
        vec!["BT23-006".to_string()],
        "…and with the [Appmon] one, the same way"
    );
}

/// The question is SYMMETRIC: a gained name counts whichever side of "share a name with it" it
/// sits on (Q2901/Q2902 — the gained names ARE the Digimon's names for a reference about that
/// Digimon; evidence A−, `docs/rulings/identity-and-text.md`). Before this, the chosen card's
/// name set left the gain out, so choosing the plain アグモン killed both while choosing the
/// host killed only the host.
#[test]
fn a_gained_name_is_shared_in_both_directions() {
    fn survivors(chosen: Iid) -> Vec<String> {
        let reg = Registry::new(vec![
            &card_bt1_084::CARD,
            &card_bt1_025::CARD,
            &card_bt17_102::CARD,
            &card_bt1_010::CARD, // アグモン, Lv.3
        ]);
        let mut g = main_game(8);
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT1-025".into()]));
        g.players[0].hand = vec!["BT1-084".into()];
        g.players[0].deck = vec!["BT1-084".into()];
        g.players[1]
            .battle
            .push(Instance::new(10, vec!["BT1-010".into(), "BT17-102".into()]));
        g.players[1].battle.push(inst(11, "BT1-010"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints.complete_order(selected, &[]).unwrap();
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }
            guard += 1;
            r = match e
                .decision()
                .expect("a pending decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&chosen) => {
                    e.answer_choice(Answer::Iids(vec![chosen]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        e.committed().players[1]
            .battle
            .iter()
            .filter_map(|i| i.stack_top())
            .cloned()
            .collect()
    }
    assert!(
        survivors(11).is_empty(),
        "choosing the plain アグモン takes the host that answers to that name too"
    );
    assert!(
        survivors(10).is_empty(),
        "and choosing the host takes the アグモン — the same answer, asked the other way"
    );
}

/// The mirror, and the control. BT25-095's 「カリスモン」 read sits on a card with no [Appmon]
/// trait, so it reaches BT25-058 and not BT21-073; an ordinary name is untouched by any of this.
#[test]
fn the_collision_rule_is_symmetric_and_reaches_no_other_name() {
    assert!(
        crate::card_def::name_is_for(&card_bt25_095::CARD, &card_bt25_058::CARD, "カリスモン"),
        "a non-Appmon referrer names the non-Appmon カリスモン"
    );
    assert!(
        !crate::card_def::name_is_for(&card_bt25_095::CARD, &card_bt21_073::CARD, "カリスモン"),
        "…and not the [Appmon] one"
    );
    assert!(
        crate::card_def::name_is_for(&card_bt21_101::CARD, &card_bt21_073::CARD, "カリスモン"),
        "an [Appmon] referrer names the [Appmon] カリスモン"
    );
    assert!(
        !crate::card_def::name_is_for(&card_bt21_101::CARD, &card_bt25_058::CARD, "カリスモン"),
        "…and not the other one"
    );
    // A name the official table does not list is untouched, whoever refers to it.
    assert!(
        crate::card_def::name_is_for(&card_bt21_101::CARD, &card_bt11_040::CARD, "スカモン"),
        "an ordinary name has one identity, and the referrer's family does not enter it"
    );
}

// ---- 「シスタモン ノワール」 -------------------------------------------------------------------

/// BT7-083's `[On Play]` places 「シスタモン ノワール」 — exactly that card — from hand or trash to
/// delete an opponent's Digimon. The English localisation prints "Sistermon Ciel" on BOTH sisters
/// (Q1470: the two names are swapped on purpose), so the English read could not tell them apart.
#[test]
fn the_awakened_sister_places_only_noir() {
    fn opponent_survives(sister: &'static CardDef) -> bool {
        let reg = Registry::new(vec![&card_bt7_083::CARD, sister, &card_bt12_022::CARD]);
        let mut g = main_game(14);
        g.players[0].hand = vec!["BT7-083".into(), (sister.number.to_string()).into()];
        g.players[1].battle.push(inst(10, "BT12-022")); // play cost 4 — inside the delete's cap
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        run(&mut e, r, 10);
        e.committed().players[1].battle.iter().any(|i| i.iid == 10)
    }
    assert!(
        !opponent_survives(&card_bt6_084::CARD),
        "BT6-084 IS 「シスタモン ノワール」, so the placement cost is payable and the delete happens"
    );
    assert!(
        opponent_survives(&card_bt10_085::CARD),
        "BT10-085 is 「シスタモン シエル」 — a different card, so there is nothing to place"
    );
}

// ---- the identity primitives, pinned synthetically ---------------------------------------------

/// SYNTHETIC — no pool card puts two collision-family cards into one distinct-names requirement
/// today, so the real entry-point tests above cannot reach `same_name_identity` /
/// `name_identity_key` at all. These two pin the identity primitives directly, through the two
/// requirements that ask "are these the same name?": a `distinct_names` DigiXros (§7-2, via
/// `LiveCard::same_name_as`) and an Assembly (§7-3, via `assembly_fit` and the per-option
/// `name_keys` the UI greys duplicates with).
static HACK_PLAIN: CardDef = CardDef {
    number: "T483-HP",
    name: "ハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::MINI_DRAGON],
    ..CardDef::EMPTY
};
static HACK_APPMON: CardDef = CardDef {
    number: "T483-HA",
    name: "ハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::APPMON],
    ..CardDef::EMPTY
};
/// The control pair: one ordinary name, one family — one name however it is asked.
static PLAIN_A: CardDef = CardDef {
    number: "T483-PA",
    name: "テストモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::MINI_DRAGON],
    ..CardDef::EMPTY
};
static PLAIN_B: CardDef = CardDef {
    number: "T483-PB",
    name: "テストモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::MINI_DRAGON],
    ..CardDef::EMPTY
};

static XROS_DISTINCT: CardDef = CardDef {
    number: "T483-XD",
    name: "クロステストモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(9),
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 1,
        distinct_numbers: false,
        distinct_names: true,
    }],
    ..CardDef::EMPTY
};

/// §7-2 "w/different names": the two 「ハックモン」 are different names, so the pair fills a
/// `distinct_names` line; two cards that really do share a name do not.
#[test]
fn a_distinct_names_digixros_counts_the_two_collision_families_as_two_names() {
    fn plays(a: &'static CardDef, b: &'static CardDef) -> bool {
        let reg = Registry::new(vec![&XROS_DISTINCT, a, b]);
        let mut g = main_game(12);
        g.players[0].hand = vec![
            "T483-XD".into(),
            (a.number.to_string()).into(),
            (b.number.to_string()).into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Hand(1),
                crate::XrosMaterialData::Hand(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints.complete_order(selected, &[]).unwrap();
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        !e.committed().players[0]
            .hand
            .iter()
            .any(|card| card.number() == &"T483-XD".to_string())
    }
    assert!(
        plays(&HACK_PLAIN, &HACK_APPMON),
        "完全同一名称: the [Appmon] ハックモン and the other one are two names"
    );
    assert!(
        !plays(&PLAIN_A, &PLAIN_B),
        "control: one ordinary name carried twice is still one name"
    );
}

static ASM_DISTINCT: CardDef = CardDef {
    number: "T483-AD",
    name: "アセンブルテストモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(9),
    assembly: Some(AssemblyReq {
        discount: 2,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            is: |d| d.is_digimon_card(),
            count: 2,
        }]),
        distinct_names: true,
    }),
    ..CardDef::EMPTY
};

/// §7-3 "w/different names": the same question on the Assembly side, where it is answered twice —
/// once by `assembly_fit` when the submitted pair is validated, and once by the per-option
/// `name_keys` the pick hands the UI.
#[test]
fn an_assembly_distinct_names_slot_keys_the_two_collision_families_apart() {
    // A third candidate so the slot is a real CHOICE — with exactly two the engine fills the
    // slot itself and never raises the pick whose keys this is about.
    static FILLER: CardDef = CardDef {
        number: "T483-FL",
        name: "フィラーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MINI_DRAGON],
        ..CardDef::EMPTY
    };
    fn accepts(a: &'static CardDef, b: &'static CardDef) -> bool {
        let reg = Registry::new(vec![&ASM_DISTINCT, a, b, &FILLER]);
        let mut g = main_game(12);
        g.players[0].hand = vec!["T483-AD".into()];
        g.players[0].trash = vec![a.number.into(), b.number.into(), "T483-FL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Assembly {
                player: 0,
                hand_idx: 0,
                trash_indices: vec![]
            }),
            StepResult::AwaitDecision
        );
        let allowed = match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseMaterials { constraints, .. } => constraints.accepts(&[0, 1]),
            k => panic!("expected ChooseMaterials, got {k:?}"),
        };
        assert_eq!(e.decision().unwrap().prompt.selection_order, vec![0, 1, 2]);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            if allowed {
                StepResult::Idle
            } else {
                StepResult::AwaitDecision
            }
        );
        if allowed {
            assert_eq!(
                e.game().players[0].battle[0].stack(),
                &[b.number, a.number, ASM_DISTINCT.number]
            );
        } else {
            assert!(matches!(
                e.decision().unwrap().kind.selection_kind(),
                DecisionKind::ChooseMaterials { .. }
            ));
            assert_eq!(e.game().players[0].trash.len(), 3);
            assert!(e.game().players[0].battle.is_empty());
        }
        allowed
    }
    assert!(
        accepts(&HACK_PLAIN, &HACK_APPMON),
        "the two families have different names"
    );
    assert!(!accepts(&PLAIN_A, &PLAIN_B), "the same name is refused");
}

/// SYNTHETIC — `Scope::YourOtherSameName` (BT5-063, EX1-051) is the SECOND asker of the same-name
/// question, inside the persistent fold, and no pool card carries it on a collision name. This
/// pins that it goes through the one implementation: the aura reaches its own family and not the
/// other. It also stands as the in-fold budget evidence — the read runs inside
/// `collect_modifiers` and terminates.
#[test]
fn a_same_name_aura_does_not_cross_families() {
    static AURA_PLAIN: CardDef = CardDef {
        number: "T483-AU",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MINI_DRAGON],
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourOtherSameName,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_pctx| vec![Modifier::Dp(4000)]),
        }],
        ..CardDef::EMPTY
    };
    static SAME_FAMILY: CardDef = CardDef {
        number: "T483-SF",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::MINI_DRAGON],
        ..CardDef::EMPTY
    };
    static OTHER_FAMILY: CardDef = CardDef {
        number: "T483-OF",
        name: "ハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![&AURA_PLAIN, &SAME_FAMILY, &OTHER_FAMILY]);
    let mut g = main_game(5);
    g.players[0].battle.push(inst(1, "T483-AU"));
    g.players[0].battle.push(inst(2, "T483-SF"));
    g.players[0].battle.push(inst(3, "T483-OF"));
    assert_eq!(
        crate::effective_dp(&g, &reg, 2),
        6000,
        "the aura reaches the ハックモン in its own family"
    );
    assert_eq!(
        crate::effective_dp(&g, &reg, 3),
        2000,
        "完全同一名称: the [Appmon] ハックモン is a different name, so the aura does not reach it"
    );
}
