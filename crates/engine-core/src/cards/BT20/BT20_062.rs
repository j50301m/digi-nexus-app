//! BT20-062 Candlemon（キャンドモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 /
//!   digivolve Purple 0 from Lv.2 / Rookie / Data / [Flame].
//! [Effect]
//!   ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it battled.)
//!   (Rule) Trait: Has [Ghost] Type.
//! [Inherited]
//!   [On Deletion] By trashing 1 card in your hand, delete 1 of your opponent's level 4 or lower
//!     Digimon.
//! [Security] (none)
//!
//! - printed ＜Retaliation＞ (§16-13): a printed `Property::Retaliation` icon (applies while Candlemon
//!   is the active top card).
//! - "(Rule) Trait: Has [Ghost] Type" (§A7): a rule trait — `rule_traits: ["ゴースト型"]` is folded into
//!   `base_traits` (so Candlemon counts as a [Ghost] for trait-matching effects) WITHOUT being a
//!   printed type. The printed type stays [Flame]; [Ghost] is added by the rule.
//! - inherited `[On Deletion]` (`ActiveAt::Inherited`): fires when the Digimon Candlemon sits UNDER is
//!   deleted (§4-3-3 / §15-3-4 "this card"). §15-7 optional cost = trash 1 card in your hand (no
//!   restriction): an empty hand is unpayable → not offered; §15-7-5 the absence of a ≤Lv.4 opponent
//!   does NOT withhold the offer, so the delete target is picked in the continuation. Labeled yes/no
//!   gate (may decline); then trash 1 hand card (`Op::TrashFromHand`) and delete 1 opponent Digimon
//!   level ≤4 (`Filter::opponent_digimon().max_level(4)`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_062::COST_GATE;
use crate::decision::prompt::catalog::bt20_062::COST_PICK;
use crate::decision::prompt::catalog::bt20_062::DELETE_PICK;

static INHERITED_ON_DELETION_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // The benefit: delete 1 opponent level-4-or-lower Digimon (mandatory pick — a target exists).
            if let Some(del) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(4),
                false,
                &DELETE_PICK,
            )? {
                ops.push(Op::Delete { iid: del });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT20-062",
    name: "キャンドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FLAME],
    // (Rule) Trait: Has [Ghost] Type — added to base_traits without being a printed type.
    rule_traits: &["ゴースト型"],
    properties: &[Property::Retaliation],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] By trashing 1 card in your hand, delete 1 of your opponent's level 4 or lower Digimon.",
            "【消滅時】自分の手札1枚を破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。",
            "【消滅時】廢除我方手牌1張，消滅對方1隻Lv.4以下的數碼寶貝。",
            "【消灭时】可丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.4的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnDeletion,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &INHERITED_ON_DELETION_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The attacker is Lv.5 (above the level-4 cap) so it is NEVER itself an eligible [On Deletion]
    // delete target — keeping the "no ≤Lv4 opponent" scenario clean (its DP 5000 still deletes the
    // DP-2000 host in battle; battle deletion is by DP, independent of level).
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent level-3 Digimon (the delete target).
    static OPP_LE4: CardDef = CardDef {
        number: "T-OL4",
        name: "OppLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OBG",
        name: "OppBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn printed_retaliation_and_rule_ghost() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT20-062"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "printed ＜Retaliation＞"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "ゴースト型"),
            "(Rule) Trait adds [Ghost] to effective traits"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "火炎型"),
            "printed [Flame] type still present"
        );
    }

    /// p1's 5000 attacker deletes p0's host carrying Candlemon as a digivolution card.
    fn deletion_game(hand: &[&str], opp: &[(crate::Iid, &str)]) -> (Game, Registry) {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER, &OPP_LE4, &OPP_BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-062", "T-HOST"], true));
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[1].battle.push(inst(2, &["T-ATK"], false));
        for &(iid, card) in opp {
            g.players[1].battle.push(inst(iid, &[card], false));
        }
        (g, reg)
    }

    // [On Deletion]: pay the cost (trash 1 hand card) → delete the opponent's level-4-or-lower Digimon.
    #[test]
    fn deletion_pays_cost_and_deletes_le4() {
        let (g, reg) = deletion_game(&["T-FILL"], &[(10, "T-OL4"), (11, "T-OBG")]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The Lv.6 must NOT be offered (level ≤4 only).
                    assert!(options.contains(&10) && !options.contains(&11));
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the hand card was trashed as cost"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤Lv4 opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 opponent stays (over the cap)"
        );
    }

    // [On Deletion]: decline the optional cost → no trash, no delete (revert-proof for the gate).
    #[test]
    fn decline_cost_does_nothing() {
        let (g, reg) = deletion_game(&["T-FILL"], &[(10, "T-OL4")]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the optional cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "declined → hand card kept"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "declined → opponent Digimon survives"
        );
    }

    // §15-7-5: with no level-4-or-lower opponent Digimon the gate is still offered, and saying yes
    // really trashes the hand card — the delete simply finds nobody.
    #[test]
    fn the_cost_gate_is_offered_with_no_le4_target() {
        // Only a Lv.6 opponent besides the Lv.5 attacker → the benefit has no candidate.
        let (g, reg) = deletion_game(&["T-FILL"], &[(11, "T-OBG")]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE)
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
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the trash gate was offered with an empty benefit");
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "the cost was really paid");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 opponent is untouched (no ≤Lv.4 target existed)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }
}
