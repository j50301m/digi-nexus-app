//! BT16-067 Lopmon (X Antibody)（ロップモンX抗体） — Digimon / Purple·Green / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Beast]/[X Antibody].
//! Digivolve: Purple/Green Lv.2: Cost 1.
//! Special Digivolution Condition: [Digivolve] [Kokomon]/[Lopmon]: Cost 0.
//! Effect: [On Play] [When Digivolving] By trashing 1 card in your hand, 1 of your Digimon gets
//!           +3000 DP for the turn.
//! Inherited: [Your Turn] [Once Per Turn] When an effect plays one of your Digimon, ＜Draw 1＞.
//! Security: (none)
//!
//! - "(X Antibody)" is PART OF the printed name, NOT a §2-3-1-4 suffix — that clause covers `ACE`
//!   only, and the JA face prints one unbracketed name 「ロップモンX抗体」. So NO `also_named`.
//! - two special digivolve lines `[Digivolve] [Kokomon]/[Lopmon]: Cost 0` → two `name_exact` lines
//!   (one [Kokomon], one [Lopmon]), cost 0 — both §2-3-1-2 EXACT, so they want the plain forms and
//!   this card does NOT satisfy its own [Lopmon] line.
//! - effect[0]/[1] same body (`[On Play]` + `[When Digivolving]`): the §15-7 cost = trash 1 card from
//!   YOUR hand; if paid, 1 of your Digimon gets +3000 DP for the turn. §15-7-4 makes that cost
//!   optional, so a labeled yes/no gate opens the run and an empty hand (an unpayable cost) is the
//!   only skip. The DP recipient is read in the continuation.
//! - inherited `[Your Turn][OPT]` `When::WhenPlayedByEffect`: when an effect plays one of YOUR Digimon,
//!   ＜Draw 1＞ (the ST19-14 own-side idiom, no cost).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_067::DP_PICK;
use crate::decision::prompt::catalog::bt16_067::TRASH_GATE;
use crate::decision::prompt::catalog::bt16_067::TRASH_PICK;

const TRASH_THEN_BUFF_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2: the target is chosen only once the cost was actually paid.
            let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: target,
                delta: 3000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

/// inherited `[Your Turn][OPT]` `When::WhenPlayedByEffect`: an effect played one of YOUR Digimon →
/// ＜Draw 1＞.
fn inherited_draw_on_own_effect_play(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let CardPlayFacts { player, .. } = play.receipt();
        if ctx.game.turn() != ctx.controller || *player != ctx.controller {
            return false; // [Your Turn] + "one of YOUR Digimon"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-067",
    name: "ロップモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Kokomon]/[Lopmon]: Cost 0 (two name lines).
        DigivolveReq {
            cost: 0,
            name_exact: Some("チョコモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 0,
            name_exact: Some("ロップモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When an effect plays one of your Digimon, ＜Draw 1＞.",
                "【自分のターン】[ターンに1回]効果で自分のデジモンが登場したとき、≪1ドロー≫。",
                "【我方回合】［每回合1次］我方數碼寶貝因效果登場時，《1抽》。",
                "【我方的回合】[每回合1次]当我方的数码宝贝通过效果登场时，《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing 1 card in your hand, 1 of your Digimon gets +3000 DP for the turn.",
                "【登場時】【進化時】自分の手札を1枚破棄することで、ターン終了まで、自分のデジモン1体をDP+3000。",
                "【登場時】【進化時】廢除我方手牌1張，並在回合結束前，我方1隻數碼寶貝的DP值+3000。",
                "【登场时】【进化时】可丢弃我方的1张手牌，直到回合结束为止，我方1只数码宝贝的DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_THEN_BUFF_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_THEN_BUFF_STAGES,
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_draw_on_own_effect_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OWN: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An own-side card whose [On Play] plays one of YOUR Digimon by effect (inherited box test).
    static EFFECT_PLAYER: CardDef = CardDef {
        number: "T-EFP",
        name: "Effplaymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let p = ctx.controller;
                    if ctx.game.deck_len(p) == 0 {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: p,
                            zone: Zone::DeckTop,
                            index: ctx.game.deck_len(p).saturating_sub(1),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: false,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash 1 hand → 1 own Digimon +3000 DP. (Fires Lopmon's own [On Play], which shares
    // `trash_then_buff` with [When Digivolving]; another own Digimon (iid 2) receives the buff.)
    #[test]
    fn trash_buffs_own_digimon() {
        let reg = Registry::new(vec![&CARD, &OWN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // An own Digimon already on the field (iid 2) to receive the buff; play Lopmon from hand to
        // fire its [On Play].
        g.players[0].battle.push(inst(2, &["T-FIL"]));
        g.players[0].hand = vec!["BT16-067".into(), "T-FIL".into()]; // play idx 0, leaves a card to trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash hand idx 0
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // buff iid 2
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            2000 + 3000,
            "the chosen own Digimon got +3000 DP"
        );
    }

    // §15-7-4: the "by trashing 1 card in your hand" cost is offered as a labeled gate, and
    // answering yes really pays it. (The DP recipient can never be empty — the carrier is itself one
    // of your Digimon whenever this box runs.)
    #[test]
    fn the_trash_gate_is_offered_before_the_cost_is_paid() {
        let reg = Registry::new(vec![&CARD, &OWN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FIL"]));
        g.players[0].hand = vec!["BT16-067".into(), "T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&TRASH_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the trash gate was offered");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FIL"),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // §15-7-4: declining the gate trashes nothing and buffs nothing.
    #[test]
    fn declining_the_trash_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OWN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-FIL"]));
        g.players[0].hand = vec!["BT16-067".into(), "T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FIL"),
            "the cost card stayed in hand"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            2000,
            "no +3000 DP was granted"
        );
    }

    // inherited [Your Turn]: an effect plays one of YOUR Digimon → ＜Draw 1＞.
    #[test]
    fn inherited_draws_when_effect_plays_own_digimon() {
        let reg = Registry::new(vec![&CARD, &EFFECT_PLAYER, &OWN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        // Lopmon BURIED under a Lv.4 so its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT16-067", "T-OWN"]));
        g.players[0].hand = vec!["T-EFP".into()];
        // Two deck cards: one is effect-played, the other is the inherited draw.
        g.players[0].deck = vec!["T-FIL".into(), "T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // Effplaymon left the hand; the effect-played Digimon entered; the inherited Draw 1 then ran.
        // Net: a card was drawn (deck shrank by the play + the draw, hand has the drawn card).
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FIL"),
            "inherited ＜Draw 1＞ fired when an effect played your Digimon"
        );
    }

    // X-Antibody trait + the two name reads stay SPLIT: "(X Antibody)" is part of the printed name
    // (§2-3-1-4 covers `ACE` only), so a bare [Lopmon] bracket does not see this card while a
    // "w/[Lopmon] in its name" read still does.
    #[test]
    fn trait_and_name_reads_stay_split() {
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
        assert!(
            !crate::test_name_is(&CARD, "ロップモン"),
            "no §2-3-1-4 alias: the exact-name read must NOT match"
        );
        assert!(
            crate::test_name_contains(&CARD, "ロップモン"),
            "the §2-3-1-3 name-contains read still matches"
        );
        assert!(crate::test_name_is(&CARD, "ロップモンX抗体"));
    }

    // box1 [When Digivolving]: digivolving into Lopmon X also offers the trash-then-buff.
    #[test]
    fn when_digivolving_trash_buffs_own_digimon() {
        static SRC2: CardDef = CardDef {
            number: "T-S2",
            name: "Src2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(2),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN, &FILLER, &SRC2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 1; // digivolve cost 1
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S2"])); // digivolve target
        g.players[0].battle.push(inst(2, &["T-FIL"])); // buff target
        g.players[0].hand = vec!["BT16-067".into(), "T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            2000 + 3000,
            "the chosen own Digimon got +3000 DP"
        );
    }
}
