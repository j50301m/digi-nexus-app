//! BT12-109 Overflowing Power（滾る力） — Purple Option, play cost 0, [Hunter].
//! Effect: While you have a Tamer with the [Hunter] trait in play, you may use this card without
//!           meeting its color requirements.
//!         [Main] Digivolve 1 of your Digimon into a Digimon card with ＜Save＞ in its text under one of
//!           your Tamers for its digivolution cost.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.

use crate::cards::prelude::*;

fn hunter_tamer_waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.is_tamer() && crate::card_query::catalog::bt12_109::TRAIT_EXACT_1.matches(&d)
    })
}

use crate::decision::prompt::catalog::bt12_109::INTO_PICK;
use crate::decision::prompt::catalog::bt12_109::SOURCE_PICK;

/// `[Main]` (G3): digivolve a field Digimon into a ＜Save＞-text Digimon stored under a Tamer for its
/// digivolution cost. Enumerate the controller's under-Tamer cards that print ＜Save＞ and whose
/// digivolution line accepts the chosen source's top.
fn main_overflowing_power(ctx: &Ctx) -> RunResult {
    let sources: Vec<_> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|source| {
            !ctx.under_tamer_digivolution_candidates(source, |d| {
                d.is_digimon_card() && crate::card_query::catalog::bt12_109::SAVE_TEXT.matches(&d)
            })
            .is_empty()
        })
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(source) = ctx
        .pick_from_iids_prompt(sources, 1, 1, &SOURCE_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    // The under-Tamer ＜Save＞-Digimon cards whose digivolution line the source's top satisfies.
    let locations = ctx.under_tamer_digivolution_candidates(&source, |d| {
        d.printed_card_type() == CardType::Digimon
            && crate::card_query::catalog::bt12_109::SAVE_TEXT.matches(&d)
    });
    if locations.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(card) = ctx
        .choose_under_locations_prompt(&locations, (1, 1), &INTO_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DigivolveFromUnderTamer {
        target: source,
        card,
        payment: Payment::FULL,
    }]))
}

fn security_overflowing_power(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-109",
    name: "滾る力",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(0),
    traits: &[crate::TypeTrait::HUNTER],
    color_waiver: Some(hunter_tamer_waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Digivolve 1 of your Digimon into a Digimon card with ＜Save＞ in its text under one of your Tamers for its digivolution cost.",
                "【メイン】自分のデジモン1体を自分のテイマーの下にある≪セーブ≫の記述があるデジモンカード1枚に進化コストを支払って進化させる。",
                "【主要】我方1隻數碼寶貝可耗費進化消耗值進化成我方馴獸師下面1張有記載《儲存》的數碼寶貝卡。",
                "【主要】支付进化费用，将我方1只数码宝贝进化成我方驯兽师下方1张记述有《保存》的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_overflowing_power(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_overflowing_power(ctx),
            },
        ),
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HUNTER_TAMER: CardDef = CardDef {
        number: "T-HT",
        name: "Hunter Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red], // not purple → exercises the colour waiver
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::HUNTER],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Colour waiver: a [Hunter] Tamer (no purple source) still lets the Option be used.
    #[test]
    fn color_waived_with_hunter_tamer() {
        let reg = Registry::new(vec![&CARD, &HUNTER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT12-109".into()];
        g.players[0].battle.push(inst(1, &["T-HT"])); // [Hunter] Tamer (red, not purple)
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_use_option(0, 0),
            "colour waived by the [Hunter] Tamer"
        );
    }

    // A Lv.3 source whose top a Lv.4 ＜Save＞ target accepts (purple Lv.3 → purple Lv.4 line).
    static SOURCE_LV3: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 ＜Save＞-text Digimon stored under a Tamer; its digivolve line = purple Lv.3 cost 2.
    static SAVE_LV4: CardDef = CardDef {
        number: "T-SAVE4",
        name: "Save4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        prints_save: true,
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // [Main] (G3): digivolve a field Digimon INTO a ＜Save＞-text Digimon stored under a Tamer, for its
    // digivolution cost (via Op::DigivolveFromUnderTamer through the ONE settle path). Revert the
    // engine op / the [Main] wiring and the Save card stays under the Tamer → this fails.
    #[test]
    fn main_digivolves_into_under_tamer_save_card() {
        let reg = Registry::new(vec![&CARD, &HUNTER_TAMER, &SOURCE_LV3, &SAVE_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT12-109".into()];
        // A [Hunter] Tamer (TOP) with a ＜Save＞ Lv.4 card stored UNDER it (below the top).
        g.players[0].battle.push(inst(1, &["T-SAVE4", "T-HT"])); // Save4mon stored under the Tamer top
        // The source Digimon to digivolve.
        g.players[0].battle.push(inst(2, &["T-SRC"]));
        g.players[0].deck = vec!["T-SRC".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // the source
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the target
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source still on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-SAVE4"),
            "Save4mon is now the new top (digivolved onto the source)"
        );
        // The Tamer no longer carries the Save card.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert_eq!(
            tamer.stack().len(),
            1,
            "the under-Tamer Save card left the Tamer's stack"
        );
    }

    // [Security]: add this card to its owner's hand.
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-FOE"])); // p1 attacker
        g.players[0].security = vec!["BT12-109".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT12-109".to_string()),
            "added to owner's hand"
        );
        assert!(c.players[0].security.is_empty(), "left the security stack");
    }
}
