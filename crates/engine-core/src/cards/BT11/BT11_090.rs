//! BT11-090 Nicolai Petrov（ニコライ・ペトロフ） — Blue Tamer, play cost 3.
//! Effect:
//!   [Start of Your Main Phase] 1 of your Digimon with [Gaomon] or [Gaogamon] in its name gains
//!     ＜Jamming＞ for the turn.
//!   [Your Turn] When an effect adds cards to your opponent's hand, by suspending this Tamer, gain 1
//!     memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: Q2116, §15-7, §2-3-1-3.

use crate::card_query::catalog::bt11_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_090::JAMMING_PICK;
use crate::decision::prompt::catalog::bt11_090::MEMORY_GATE;

/// "[Gaomon] or [Gaogamon] in its name" — the instance-aware single-source name read (so an M1
/// override is honoured); the Digimon TYPE guard rides on `Filter::your_digimon()` at the call site.
fn gaomon_or_gaogamon_iid(ctx: &Ctx, iid: Iid) -> bool {
    ctx.matches_name(&iid, &query::NAME_CONTAINS_1)
        || ctx.matches_name(&iid, &query::NAME_CONTAINS_GAOGAMON)
}

fn start_main_grant_jamming(ctx: &Ctx) -> RunResult {
    // "1 of your Digimon with [Gaomon]/[Gaogamon] in its name" — a labeled mandatory pick over the
    // matching friendlies (the name read happens on the candidate build).
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| gaomon_or_gaogamon_iid(ctx, iid.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // no candidate → skip
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &JAMMING_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::Jamming,
        duration: Duration::ThisTurn,
    }]))
}

const OPPONENT_HAND_GREW_GAIN_MEMORY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::CardAddedToHand { player, count } = ctx.event.clone() else {
            return false;
        };
        // M8 delivers this ONLY to the hand-grower's OPPONENT — defensive re-check that the grower is
        // the controller's opponent (and that something was actually added).
        if player == ctx.controller || count == 0 {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 cost = suspend THIS Tamer: unavailable if already suspended / can't suspend / declined.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MEMORY_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::CardAddedToHand {
                player: _,
                count: _,
            } = ctx.event.clone()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-090",
    name: "ニコライ・ペトロフ",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] 1 of your Digimon with [Gaomon] or [Gaogamon] in its name gains ＜Jamming＞ for the turn.",
                "【自分のメインフェイズ開始時】このターンの間、名称に「ガオモン」か「ガオガモン」を含む自分のデジモン1体は、≪ジャミング≫を得る。",
                "【我方主要階段開始時】此回合內，我方1隻名稱包含「迦奧獸」或「迦奧迦獸」的數碼寶貝，獲得《干擾》。",
                "【我方的主要阶段开始时】本回合中，我方1只名称中包含“加奥兽”或“加奥加兽”的数码宝贝获得《干扰》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When an effect adds cards to your opponent's hand, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】効果で相手の手札が増えたとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】對方因效果而增加手牌時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当对方的手牌因效果而增加时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main_grant_jamming(ctx),
            },
        ),
        Effect::staged(
            When::OpponentCardAddedToHand,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &OPPONENT_HAND_GREW_GAIN_MEMORY_STAGES,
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

    static GAOMON: CardDef = CardDef {
        number: "T-GAO",
        name: "ガオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 `[On Play]` Digimon whose effect grows p1's OWN hand by 1 (→ OpponentCardAddedToHand fires
    // on p0's Nicolai as the opponent-side reactor).
    static GROWER: CardDef = CardDef {
        number: "T-GROW",
        name: "Growmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // [Start of Your Main Phase]: drive the trigger directly by stepping through the breeding phase.
    // Easier: invoke the effect run on a synthetic Ctx is engine-internal; instead advance a turn so
    // the StartOf(Main) trigger fires for the turn player. We assert via the granted keyword.
    #[test]
    fn start_main_grants_jamming_to_gaomon() {
        let reg = Registry::new(vec![&CARD, &GAOMON, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // about to advance into Main → StartOf(Main) fires
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, "BT11-090")); // Nicolai
        g.players[0].battle.push(on_field(2, "T-GAO")); // a Gaomon
        g.players[0].battle.push(on_field(3, "T-OTH")); // a non-Gaomon (not eligible)
        let mut e = Engine::new(g, &reg);
        // Advance from Breeding to Main (the turn player's main-phase start).
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // the labeled Gaomon pick (only T-GAO qualifies → may auto-resolve or prompt).
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick: Vec<crate::Iid> = options.into_iter().take(1).collect();
                    e.answer_choice(Answer::Iids(pick))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Jamming),
            "Gaomon gained ＜Jamming＞"
        );
        assert!(
            !crate::has_keyword(c, &reg, 3, Property::Jamming),
            "the non-Gaomon did not"
        );
    }

    // [Your Turn]: an effect grows the OPPONENT's hand → by suspending Nicolai, gain 1 memory.
    #[test]
    fn opponent_hand_grew_gains_memory_by_suspending() {
        let mut g = game();
        // p0 is the turn player (Nicolai's [Your Turn]); p1 (opponent) plays a self-hand-grower by
        // effect. To grow the OPPONENT's hand on YOUR turn we need a p1-controlled effect-hand-add;
        // simplest: the GROWER belongs to p1 and is played by p1's own effect is awkward. Instead we
        // model "an effect adds cards to your opponent's hand" by having the GROWER be p1's and an
        // effect (its [On Play]) draw for p1. We hard-play it as p1 during p0's turn is illegal; so we
        // drive the event by making a p0 effect that draws for p1.
        let _ = &GROWER;
        // Use a p0 [Main] Digimon whose effect makes the OPPONENT (p1) draw 1.
        static OPP_DRAW: CardDef = CardDef {
            number: "T-OPPD",
            name: "OppDrawmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: 1 - ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_DRAW]);
        g.players[0].battle.push(on_field(1, "BT11-090")); // Nicolai (reactor, unsuspended)
        g.players[0].battle.push(on_field(2, "T-OPPD")); // the effect that grows p1's hand
        g.players[1].deck = vec!["X".into(); 3]; // p1 has cards to draw
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend to gain memory
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Nicolai suspended (the cost)"
        );
        assert_eq!(crate::memory_from(c, 0) - before, 1, "gained 1 memory");
    }

    #[test]
    fn security_plays_nicolai_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT11-090".into()];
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
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT11-090")),
            "Nicolai played from security for free"
        );
    }
}
