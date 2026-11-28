//! EX9-065 Titamon ACE（タイタモンACE） — Digimon / Purple・Green / Lv.6 / DP 12000 / play 7 / Mega / Virus /
//!   [Shaman]/[DM]/[Ver.4].
//! Digivolve (standard): Purple・Green Lv.5: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[DM] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the
//!     cost.)
//!   ＜Scapegoat＞
//!   [On Play] [When Digivolving] You may play 1 level 4 or lower [DM] trait Digimon card from your trash
//!     without paying the cost.
//!   [All Turns] All of your [Ver.4] trait Digimon gain ＜Blocker＞ and ＜Retaliation＞.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!   than those, lose 4 memory.)
//! [Inherited] (none — a Lv.6 Mega ACE prints no inherited box)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_065::PLAY_TRASH_GATE;

/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX9-065");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// A trash card that is a level-4-or-lower [DM] trait Digimon.
fn is_le4_dm_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::ex9_065::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: you may play 1 level-4-or-lower [DM] Digimon from the trash free.
fn on_play_when_dig(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], is_le4_dm_digimon, &PLAY_TRASH_GATE)
}

/// `Scope::YourInstanceMatching` predicate: a field Digimon with the [Ver.4] trait.
fn ver4_digimon(def: &FieldCard<'_>, _inst: CardInstanceRead<'_>) -> bool {
    def.is_digimon() && crate::card_query::catalog::ex9_065::TRAIT_EXACT_2.matches(&def)
}
pub static CARD: CardDef = CardDef {
    number: "EX9-065",
    name: "タイタモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 dual-colour standard line = two single-colour OR-lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[DM] trait: Cost 3 (trait-gated, no colour).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_4,
    ],
    also_named: &["タイタモン"],
    properties: &[
        Property::BlastDigivolve,
        Property::Overflow(4),
        Property::Scapegoat,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may play 1 level 4 or lower [DM] trait Digimon card from your trash without paying the cost.",
                "【登場時】【進化時】自分のトラッシュから、特徴に「DM」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】從我方廢卡區中，1張擁有「DM」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方的废弃区中，不支付费用登场1张拥有“DM”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourInstanceMatching(ver4_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Blocker),
                Modifier::Keyword(Property::Retaliation),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.5 [DM] source Titamon can digivolve from (and a valid Blast source).
    static P5DM: CardDef = CardDef {
        number: "T-P5DM",
        name: "Purple5dmmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // A level-4 [DM] Digimon in the trash (a legal free-play target).
    static DM4: CardDef = CardDef {
        number: "T-DM4",
        name: "Dm4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // A level-5 [DM] Digimon in the trash (NOT eligible — level > 4).
    static DM5: CardDef = CardDef {
        number: "T-DM5",
        name: "Dm5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // A [Ver.4] Digimon of yours (should GAIN ＜Blocker＞ + ＜Retaliation＞).
    static V4: CardDef = CardDef {
        number: "T-V4",
        name: "Verfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VER_4],
        ..CardDef::EMPTY
    };
    // A non-[Ver.4] Digimon of yours (should NOT gain the keywords).
    static V5: CardDef = CardDef {
        number: "T-V5",
        name: "Verfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VER_5],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    // [On Play]: opt in → play a level-4 [DM] Digimon from the trash for free; the level-5 [DM] card
    // is NOT eligible (revert-proof for the level≤4 filter — it is not among the options).
    #[test]
    fn on_play_plays_le4_dm_from_trash() {
        let reg = Registry::new(vec![&CARD, &DM4, &DM5, &V4, &V5]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-065".into()];
        g.players[0].trash = vec!["T-DM5".into(), "T-DM4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-DM4".to_string()]),
            "the level-4 [DM] card came out of the trash for free"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-DM5".to_string()],
            "the level-5 [DM] card stayed in the trash"
        );
        assert_eq!(c.memory, 10 - 7, "only Titamon's own play cost was paid");
    }

    // [On Play]: declining the gate plays nothing.
    #[test]
    fn on_play_decline_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &DM4, &DM5, &V4, &V5]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-065".into()];
        g.players[0].trash = vec!["T-DM4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(false)],
        );
        assert_eq!(
            e.committed().players[0].trash,
            vec!["T-DM4".to_string()],
            "nothing left the trash"
        );
    }

    // [When Digivolving] runs the same body off the [DM] special line (Lv.5 [DM]: cost 3).
    #[test]
    fn when_digivolving_plays_le4_dm_from_trash() {
        let reg = Registry::new(vec![&CARD, &P5DM, &DM4, &DM5, &V4, &V5]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-P5DM"]));
        g.players[0].hand = vec!["EX9-065".into()];
        g.players[0].deck = vec!["T-DM4".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-DM4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // Both digivolve lines fit the purple Lv.5 [DM] host, so the engine asks WHICH cost
            // to pay first (mode 0 = the cheaper [DM] special line, cost 3).
            &[
                Answer::Number(0),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-DM4".to_string()]),
            "the trash [DM] card was played for free"
        );
        assert_eq!(c.memory, 10 - 3, "the Lv.5 [DM] special line cost 3");
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: while the opponent attacks, Titamon comes out of the
    // hand onto one of your Digimon for free.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &P5DM, &DM4, &DM5, &V4, &V5]);
        let mut g = base_game();
        g.turn = 1; // the OPPONENT's turn — the counter window belongs to p0
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-P5DM"])); // the blast source
        g.players[0].hand = vec!["EX9-065".into()];
        g.players[0].security = vec!["T-DM4".into(), "T-DM4".into()];
        g.players[1].battle.push(inst(20, &["T-DM4"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        let DecisionKind::ChooseMode { labels, .. } = &decision.kind else {
            panic!("expected the printed digivolution conditions");
        };
        let selected = labels
            .iter()
            .position(|label| label.en.contains("[DM]"))
            .expect("the original trait condition is offered");
        assert_eq!(
            e.answer_choice(Answer::Number(selected as i32)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX9-065"),
            "Titamon blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // [All Turns]: every [Ver.4] field Digimon of yours gains ＜Blocker＞ + ＜Retaliation＞; a non-[Ver.4]
    // Digimon does NOT (revert-proof for the scope predicate). Titamon itself ([Ver.4]) also gains them.
    #[test]
    fn all_turns_grants_blocker_retaliation_to_ver4() {
        let reg = Registry::new(vec![&CARD, &V4, &V5]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-065"])); // Titamon (the source, also [Ver.4])
        g.players[0].battle.push(inst(2, &["T-V4"])); // a [Ver.4] Digimon → gains
        g.players[0].battle.push(inst(3, &["T-V5"])); // a [Ver.5] Digimon → does NOT gain
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "the [Ver.4] Digimon gains ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Retaliation),
            "the [Ver.4] Digimon gains ＜Retaliation＞"
        );
        // Titamon itself carries the [Ver.4] trait → it gains the keywords too.
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "Titamon (also [Ver.4]) gains ＜Blocker＞"
        );
        // The non-[Ver.4] Digimon does NOT gain them.
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Blocker),
            "a non-[Ver.4] Digimon does not gain ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Retaliation),
            "a non-[Ver.4] Digimon does not gain ＜Retaliation＞"
        );
    }

    // The grant is OWN-side only: an OPPONENT's [Ver.4] Digimon does not gain the keywords.
    #[test]
    fn opponent_ver4_not_granted() {
        let reg = Registry::new(vec![&CARD, &V4]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-065"]));
        g.players[1].battle.push(inst(2, &["T-V4"])); // opponent's [Ver.4]
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "an opponent's [Ver.4] Digimon does not gain ＜Blocker＞ (own-side grant)"
        );
    }
}
