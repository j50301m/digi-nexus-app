//! BT5-090 Arata Sanada（真田アラタ） — Black Tamer, play cost 3.
//! Effect: [Start of Your Turn] If a Digimon card with [Unidentified] in its type is in your trash,
//!           gain 1 memory.
//!         [Your Turn] When one of your Digimon digivolves into [Diaboromon], you may suspend this
//!           Tamer to play 1 [Diaboromon] Token without paying its memory cost.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[0] `[Start of Your Turn]`: scan your trash for a Digimon with the [Unidentified] trait;
//!   if any, gain 1 memory.
//!
//! - effect[2] `[Security]`: play this Tamer for free.

use crate::card_query::catalog::bt5_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_090::SUSPEND_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let has_unidentified_digimon = ctx.game.trash(p).iter().any(|c| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon
                && crate::card_query::catalog::bt5_090::TRAIT_EXACT_1.matches(&d)
        })
    });
    if !has_unidentified_digimon {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

const WHEN_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "into [Diaboromon]" — the digivolved instance's new top must be named Diaboromon.
        let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
            return false;
        };
        if !top_card_def(ctx.game, ctx.registry, dv)
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_DIABOROMON))
        {
            return false;
        }
        // §15-7 cost = suspend THIS Tamer.
        if is_suspended(ctx.game, me) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::CreateToken {
                player: ctx.controller,
                token: "BT2-Diaboromon-Token".to_string(),
                count: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT5-090",
    name: "真田アラタ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If a Digimon card with [Unidentified] in its type is in your trash, gain 1 memory.",
                "【自分のターン開始時】自分のトラッシュに、特徴に「種族不明」を持つデジモンカードがあるとき、メモリーを+1する。",
                "【我方回合開始時】在我方廢卡區中，有擁有「種族不明」特徵的數碼寶貝卡時，記憶體+1。",
                "【我方的回合开始时】当我方废弃区中存在拥有“种族不明”特征的数码宝贝卡牌时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon digivolves into [Diaboromon], you may suspend this Tamer to play 1 [Diaboromon] Token without paying its memory cost. (Diaboromon Tokens are level 6 white Digimon with a memory cost of 14, 3000 DP, and are Mega form, Unidentified type, and Unknown attribute.)",
                "【自分のターン】自分のデジモンが「ディアボロモン」に進化したとき、このテイマーをレストさせることで、「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場させる。",
                "【我方回合】我方的數碼寶貝進化成「超惡魔獸」時，使此馴獸師休息，並使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。",
                "【我方的回合】当我方的数码宝贝进化成“超恶魔兽”时，可将此驯兽师转换为休息状态，并不支付费用登场1张“超恶魔兽”（数码宝贝・费用14・Lv.6・白・究极体・不明・种族不明・DP3000）的替代卡。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_YOU_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt2_diaboromon_token::CARD as TOKEN;

    // A Lv.6 named "Diaboromon" with a digivolve line from a black Lv.5 (so the digivolve succeeds).
    static DIABOROMON6: CardDef = CardDef {
        number: "T-DIAB6",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static BLACK5: CardDef = CardDef {
        number: "T-B5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // box2: digivolving into Diaboromon suspends the Tamer and plays a Diaboromon Token.
    #[test]
    fn digivolve_into_diaboromon_plays_token() {
        let reg = Registry::new(vec![&CARD, &DIABOROMON6, &BLACK5, &TOKEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT5-090")); // Tamer
        g.players[0].battle.push(on_field(2, "T-B5")); // black Lv.5 base
        g.players[0].hand = vec!["T-DIAB6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true)); // suspend to play the token
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-Diaboromon-Token")),
            "a Diaboromon Token was played"
        );
    }

    // box #0 [Start of Your Turn]: a [Unidentified] Digimon card is in your trash → gain 1 memory.
    #[test]
    fn start_of_turn_gains_memory_with_unidentified_in_trash() {
        let reg = Registry::new(vec![&CARD, &DIABOROMON6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT5-090"));
        g.players[0].trash = vec!["T-DIAB6".into()]; // [Unidentified] trait
        g.players[0].deck = vec!["D".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            crate::memory_from(e.committed(), 0) >= 1,
            "gained 1 memory ([Unidentified] Digimon in trash)"
        );
    }

    // box #2 [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BLACK5]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-B5")); // attacker
        g.players[0].security = vec!["BT5-090".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT5-090".to_string()]),
            "the Tamer entered the field for free from security"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a Tamer that cannot be suspended pays nothing, so no Token is played.
    #[test]
    fn a_suspend_locked_arata_plays_no_token_cannot_be_chosen() {
        let reg = Registry::new(vec![&CARD, &DIABOROMON6, &BLACK5, &TOKEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(suspend_locked(on_field(1, "BT5-090")));
        g.players[0].battle.push(on_field(2, "T-B5"));
        g.players[0].hand = vec!["T-DIAB6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            assert_ne!(
                e.decision().unwrap().prompt.source.as_deref(),
                Some(CARD.number),
                "an unavailable cost must not be offered"
            );
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Arata")
                .suspended
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT2-Diaboromon-Token")),
            "no Token for a cost that was not paid"
        );
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT5-090")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }
}
