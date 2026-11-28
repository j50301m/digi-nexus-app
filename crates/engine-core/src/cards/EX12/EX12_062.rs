//! EX12-062 Kokeshimon（コケシモン） — Digimon / Purple / Lv.4 / DP 5000 / play cost 4 / Champion / Data /
//!   [Puppet]/[Shambala]/[TB].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Puppet]/[Shambala] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] By deleting 1 of your Digimon, delete 1 of your opponent's
//!     level 4 or lower Digimon.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.
//! [Security] (none)
//!
//! - digivolve: standard Purple Lv.3 cost 2 + the SDC "Lv.3 w/[Puppet]/[Shambala] trait: Cost 2"
//!   = one trait line PER alternative (Q6735-family — each alternative carries the Lv.3 bound).
//!
//! - effect[0]/[1] `[On Play]`+`[When Digivolving]` (two Effects, one shared run — EX9-032
//!   idiom): an optional §15-7 "by deleting 1 of YOUR Digimon" cost (self included — the wording
//!   is not "other") paying for a MANDATORY delete of 1 opponent Digimon of level ≤ 4. Both a
//!   deletable own Digimon must exist for the cost to be payable; §15-7-5 leaves the opponent's
//!   lv≤4 pool to the continuation. Gate yes/no, then the own-delete pick, then the opponent pick
//!   (mandatory once opted in).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_062::DELETE_GATE;
use crate::decision::prompt::catalog::ex12_062::OPP_PICK;
use crate::decision::prompt::catalog::ex12_062::OWN_PICK;

/// `[On Play]`/`[When Digivolving]`: by deleting 1 of your Digimon, delete 1 opponent lv≤4.
const DELETE_OWN_THEN_DELETE_OPP_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DELETE_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let own = ctx.all_digimons(Filter::your_digimon());
            // §15-7-2: the cost needs a deletable own Digimon. §15-7-5: whether the opponent has a Lv.≤4
            // Digimon to delete is read after the cost is paid.
            if own.is_empty() {
                return Vec::new();
            }
            own
        },
        prompt: &OWN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let opp = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
        if opp.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(
            match ctx.pick_from_iids_prompt(opp, 1, 1, &OPP_PICK)?.first() {
                Some(target) => Outcome::Sequence(vec![Op::Delete {
                    iid: target.clone(),
                }]),
                None => Outcome::Nothing,
            },
        )
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX12-062",
    name: "コケシモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Puppet]/[Shambala] trait: Cost 2
        // — one line per trait alternative (both keep the Lv.3 bound, Q6735-family).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["パペット型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["シャンバラ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    effect_texts: &[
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
                "[On Play] [When Digivolving] By deleting 1 of your Digimon, delete 1 of your opponent's level 4 or lower Digimon.",
                "【登場時】【進化時】自分のデジモン1体を消滅させることで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅我方1隻數碼寶貝，並消滅對方1隻Lv.4以下的數碼寶貝。",
                "【登场时】【进化时】可消灭我方的1只数码宝贝，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.",
                "【アタック時】[ターン1回]≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【攻擊時】［每回合1次］《1抽》、廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。",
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
                stages: &DELETE_OWN_THEN_DELETE_OPP_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELETE_OWN_THEN_DELETE_OPP_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An own Digimon to pay the delete cost with.
    static OWN3: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Lv.3 — a legal delete target (level ≤ 4).
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Lv.5 — NOT a legal target.
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The board the [On Play] tests share: an own Digimon to pay with, plus one legal and one
    // out-of-band opponent target.
    fn play_board(opponents: &[(crate::Iid, &str)]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8; // above the play cost of 4
        g.next_iid = 30;
        g.players[0].hand = vec!["EX12-062".into()];
        g.players[0].battle.push(inst(2, &["T-OWN"]));
        for (iid, card) in opponents {
            g.players[1].battle.push(inst(*iid, &[card]));
        }
        g
    }

    // [On Play]: pay by deleting the own Digimon → delete the opponent Lv.3.
    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the payer evades ⇒ the "by deleting 1 of your Digimon" cost was not
    // executed ⇒ the opponent's Lv.3 Digimon is NOT deleted.
    #[test]
    fn an_evaded_payer_withholds_the_opponent_deletion() {
        let reg = Registry::new(vec![&CARD, &EVADER, &OPP3, &OPP5]);
        let mut g = play_board(&[(10, "T-OPP3")]);
        g.players[0].battle.clear();
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Iids(vec![2])))), // the payer
                Answer::Bool(true),                                      // the ＜Evade＞ offer
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the payer evaded (suspended, still on the field)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: the cost was not executed ⇒ the opponent Lv.3 survives"
        );
    }

    #[test]
    fn on_play_pays_own_delete_then_deletes_opponent() {
        let reg = Registry::new(vec![&CARD, &OWN3, &OPP3, &OPP5]);
        let mut e = Engine::new(play_board(&[(10, "T-OPP3"), (11, "T-OPP5")]), &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Iids(vec![2])))), // the own Digimon (cost)
                Answer::Iids(vec![10]),                                  // the opponent lv≤4 target
            ],
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2), "cost paid");
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10), "deleted");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 was never a candidate"
        );
    }

    // [When Digivolving] (the second box, same body).
    #[test]
    fn when_digivolving_pays_own_delete_then_deletes_opponent() {
        let reg = Registry::new(vec![&CARD, &OWN3, &OPP3, &OPP5]);
        let mut g = play_board(&[(10, "T-OPP3"), (11, "T-OPP5")]);
        g.players[0].battle.push(inst(1, &["T-OWN"])); // the Purple Lv.3 to digivolve from
        g.players[0].deck = vec!["T-OWN".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Iids(vec![2])))),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-062")
        );
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
    }

    // §15-7-5 (裁決 99): with only a Lv.5 opponent the delete has no target, but that is the
    // BENEFIT — the gate still opens, and the sacrifice is still paid.
    #[test]
    fn the_gate_is_offered_with_no_low_level_opponent() {
        let reg = Registry::new(vec![&CARD, &OWN3, &OPP3, &OPP5]);
        let mut e = Engine::new(play_board(&[(11, "T-OPP5")]), &reg);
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
                    == Some(&DELETE_GATE)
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
                        == Some(&DELETE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the sacrifice was offered as a labeled gate");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the sacrifice really was paid"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 was never a candidate"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid in full — only the benefit had no target"
        );
    }

    // Declining the gate: nothing is deleted ("by …" is optional, §15-7-1).
    #[test]
    fn declined_gate_deletes_nothing() {
        let reg = Registry::new(vec![&CARD, &OWN3, &OPP3, &OPP5]);
        let mut e = Engine::new(play_board(&[(10, "T-OPP3")]), &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 2));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10));
    }

    // Inherited [When Attacking][OPT]: ＜Draw 1＞ and trash 1 card in your hand.
    #[test]
    fn inherited_when_attacking_draws_then_trashes_one() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OWN3, &OPP3, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Kokeshimon buried under the attacker — that is where the inherited box lives.
        g.players[0].battle.push(inst(1, &["EX12-062", "T-HOST"]));
        g.players[0].hand = vec!["T-OWN".into()];
        g.players[0].deck = vec!["T-OPP3".into()];
        g.players[1].security = vec!["T-OWN".into()]; // so the check doesn't end the game
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0])], // trash the pre-existing hand card
        );
        let c = e.committed();
        assert!(
            c.players[0].deck.is_empty(),
            "＜Draw 1＞ took the deck card"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-OPP3".to_string()],
            "the drawn card is what is left after trashing the chosen one"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-OWN"));
    }
}
