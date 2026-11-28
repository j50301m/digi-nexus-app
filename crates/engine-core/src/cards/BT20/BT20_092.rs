//! BT20-092 Battle NPC（バトル用NPC） — Tamer / White / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [On Play] By placing 1 level 3 Digimon card from your hand under this Tamer, ＜Draw 1＞.
//!   [Start of Your Main Phase] If you don't have a Digimon, by playing 1 play cost 3 or lower Digimon
//!     card from under this Tamer without paying the cost, delete this Tamer.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! (no official Q&A for this card)
//!
//! References: §15-7, §15-7-4, §4-3-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_092::PLACE_GATE;
use crate::decision::prompt::catalog::bt20_092::PLACE_PICK;
use crate::decision::prompt::catalog::bt20_092::PLAY_GATE;
use crate::decision::prompt::catalog::bt20_092::PLAY_PICK;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// effect[1] `[On Play]`: by placing 1 Lv.3 Digimon from your hand under this Tamer, ＜Draw 1＞.
static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(|d| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(3)
        }),
        card_prompt: &PLACE_PICK,
        host: CostPlacementHost::This,
        cards: CostTamerCards::FaceUp(CostCardSources::Hand),
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
    }),
});

/// effect[2] `[Start of Your Main Phase]`: if you have no Digimon, by playing a ≤cost3 Digimon from
/// under this Tamer for free, delete this Tamer.
static START_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.game.turn() == ctx.controller && ctx.all_digimons(Filter::your_digimon()).is_empty()
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_GATE),
        payment: CostPlan::One(CostPart::PlayUnderDigimonFree {
            candidates: |ctx| {
                let Some(inst) = ctx.self_iid.clone().and_then(|iid| ctx.game.instance(&iid))
                else {
                    return vec![];
                };
                if !ctx
                    .game
                    .live_top(ctx.registry, &inst.iid())
                    .is_some_and(|d| d.is_tamer())
                {
                    return vec![];
                }
                inst.under_cards(ctx.registry)
                    .filter(|(_, d)| {
                        d.printed_card_type() == CardType::Digimon && d.is_play_cost_at_most(3)
                    })
                    .map(|(position, _)| (inst.iid(), position))
                    .collect()
            },
            prompt: &PLAY_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT20-092",
    name: "バトル用NPC",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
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
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By placing 1 level 3 Digimon card from your hand under this Tamer, ＜Draw 1＞.",
                "【登場時】自分の手札から、Lv.3のデジモンカード1枚をこのテイマーの下に置くことで、≪1ドロー≫。",
                "【登場時】從我方手牌中，將1張Lv.3的數碼寶貝卡放置在此馴獸師下面，《1抽》。",
                "【登场时】可从我方的手牌中，将1张Lv.3的数码宝贝卡牌置于此驯兽师的下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you don't have a Digimon, by playing 1 play cost 3 or lower Digimon card from under this Tamer without paying the cost, delete this Tamer.",
                "【自分のメインフェイズ開始時】自分のデジモンがいないなら、このテイマーの下にある登場コスト3以下のデジモンカード1枚をコストを支払わずに登場させることで、このテイマーを消滅させる。",
                "【我方主要階段開始時】若場上不存在我方數碼寶貝，1張此馴獸師下面登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場，並消滅此馴獸師。",
                "【我方的主要阶段开始时】若我方的场上不存在数码宝贝，则可不支付费用登场此驯兽师下方1张登场费用不高于3的数码宝贝卡牌，并消灭此驯兽师。",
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
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_MAIN_STAGES,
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

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &LV3, &LV4, &FILL])
    }

    // [On Play]: placing a Lv.3 from hand under this Tamer ＜Draw 1＞.
    #[test]
    fn on_play_places_lv3_under_and_draws() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT20-092".into(), "T-LV3".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT20-092"))
            .expect("the Tamer is on the field");
        assert!(
            tamer.stack().iter().any(|x| x == "T-LV3"),
            "the Lv.3 is placed under the Tamer"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-LV3"),
            "the Lv.3 left the hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "＜Draw 1＞ happened"
        );
    }

    // [Start of Your Main Phase]: with no Digimon, play the ≤cost3 under-card for free → delete self.
    #[test]
    fn start_main_plays_under_card_and_deletes_self() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // The Tamer with a Lv.3 (cost 3) stored under it; the controller has NO battle Digimon.
        g.players[0].battle.push(inst(1, &["T-LV3", "BT20-092"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LV3")),
            "the under-card was played for free"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-092")),
            "the Tamer deleted itself"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT20-092"),
            "the Tamer is in the trash"
        );
    }

    // §15-7-4: the "by playing …" cost is the player's choice — declining plays nothing and the
    // Tamer is not deleted.
    #[test]
    fn declining_the_play_gate_pays_nothing() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-LV3", "BT20-092"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&PLAY_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&PLAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false)) // decline
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(saw_gate, "the play cost was offered, not forced");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-LV3".to_string(), "BT20-092".to_string()]),
            "declined → nothing played and the Tamer survives with its under-card"
        );
    }

    // REVERT-PROOF: with a Digimon already on the field, the box is skipped (the Tamer survives).
    #[test]
    fn start_main_skipped_when_you_have_a_digimon() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-LV3", "BT20-092"]));
        g.players[0].battle.push(inst(2, &["T-LV4"])); // a battle Digimon exists
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-092")),
            "the Tamer survives (the box is skipped while you have a Digimon)"
        );
    }

    // box #3 [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-LV4"])); // attacker
        g.players[0].security = vec!["BT20-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT20-092".to_string()]),
            "the Tamer entered the field for free from security"
        );
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT20-092"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "≤2 memory set to 3");
    }
}
