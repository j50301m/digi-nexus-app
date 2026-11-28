//! BT3-031 Imperialdramon Dragon Mode（インペリアルドラモン：ドラゴンモード） — Blue Digimon, Lv.6, DP 12000, play cost 13, [Ancient Dragon], Free.
//! Digivolve: Blue Lv.5: Cost 5 / Green Lv.5: Cost 5 (a two-colour source line → two alternatives).
//! Effect: When one of your [Paildramon] or [Dinobeemon] would digivolve into this card in your hand,
//!         reduce the memory cost of the digivolution by 2.
//!         ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//!         [When Digivolving] Unsuspend all of your Digimon with ＜Jamming＞.
//! Inherited: (none)
//! Security: (none)
//!
//! - printed icon ＜Jamming＞ (`properties`).

use crate::cards::prelude::*;

fn flat_reduce_from_paildramon_dinobeemon(ctx: &IncomingDigivolutionCtx) -> RunResult {
    digisorption_flat_from_named(
        ctx,
        2,
        &[
            &crate::card_query::catalog::bt3_031::NAME_EXACT_1,
            &crate::card_query::catalog::bt3_031::NAME_EXACT_2,
        ],
    )
}

fn when_digivolving_unsuspend_jamming(ctx: &Ctx) -> RunResult {
    let ops: Vec<Op> = Simultaneous::Unsuspend {
        targets: ctx
            .all_digimons(Filter::your_digimon())
            .into_iter()
            .filter(|iid| ctx.has_keyword(iid, Property::Jamming))
            .collect(),
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT3-031",
    name: "インペリアルドラモン：ドラゴンモード",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_DRAGON],
    properties: &[Property::Jamming],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Unsuspend all of your Digimon with ＜Jamming＞.",
                "【進化時】≪ジャミング≫を持つ自分のデジモン全てをアクティブにする。",
                "【進化時】我方持有《干擾》的數碼寶貝全體置為活動狀態。",
                "【进化时】将我方所有拥有《干扰》效果的数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When one of your [Paildramon] or [Dinobeemon] would digivolve into this card in your hand, reduce the memory cost of the digivolution by 2.",
                "自分の「パイルドラモン」か「ディノビーモン」が手札のこのカードに進化するとき、支払う進化コストを-2する。",
                "將我方的「機甲龍獸」或「恐蜂獸」進化成手牌中這張卡片時，耗費進化消耗值-2。",
                "当我方场上的“机甲龙兽”或“恐蜂兽”将要进化成手牌中的此卡牌时，需支付的进化费用-2。",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| flat_reduce_from_paildramon_dinobeemon(ctx),
        }),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_unsuspend_jamming(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PAILDRAMON: CardDef = CardDef {
        number: "T-PAIL",
        name: "パイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OTHER_LV5: CardDef = CardDef {
        number: "T-OTH5",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // The flat −2 applies when digivolving FROM [Paildramon] (cost 5 → 3), with NO suspend cost, and
    // [When Digivolving] unsuspends all your ＜Jamming＞ Digimon (incl. the new Imperialdramon, which is
    // ＜Jamming＞, though it digivolves unsuspended anyway — assert on a separate suspended ＜Jamming＞ one).
    #[test]
    fn flat_reduce_from_paildramon_and_unsuspend_jamming() {
        // A separate friendly suspended ＜Jamming＞ Digimon to be unsuspended.
        static JAMMER: CardDef = CardDef {
            number: "T-JAM",
            name: "Jammon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            properties: &[Property::Jamming],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PAILDRAMON, &JAMMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // cost 5, the flat −2 makes it 3
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-PAIL"], false)); // the [Paildramon] source
        g.players[0].battle.push(inst(2, &["T-JAM"], true)); // a suspended ＜Jamming＞ Digimon
        g.players[0].hand = vec!["BT3-031".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // Cost 5 − 2 (flat) = 3: memory 5 → 2.
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "the flat −2 reduction applied (no suspend cost)"
        );
        // [When Digivolving] unsuspended the ＜Jamming＞ Digimon (iid 2).
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
    }

    // The flat reduction does NOT apply when the source is NOT [Paildramon]/[Dinobeemon].
    #[test]
    fn no_flat_reduce_from_other_source() {
        let reg = Registry::new(vec![&CARD, &OTHER_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-OTH5"], false)); // a non-[Paildramon] blue Lv.5
        g.players[0].hand = vec!["BT3-031".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // Full cost 5: memory 5 → 0 (no reduction).
        assert_eq!(crate::memory_from(c, 0), 0);
    }

    #[test]
    fn has_printed_jamming() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-031"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }
}
