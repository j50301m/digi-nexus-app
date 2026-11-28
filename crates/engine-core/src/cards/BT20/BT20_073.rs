//! BT20-073 MetalPhantomon（メタルファントモン） — Digimon / Purple·Black / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Cyborg]/[X Antibody].
//! Digivolve: Purple·Black Lv.4: Cost 4 (a 2-colour card = two single-colour OR lines, §4-24).
//! [Special Digivolution Condition] [Digivolve] [Phantomon]: Cost 1.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] By deleting 1 of your Digimon, delete 1 of your opponent's level 5 or
//!     lower Digimon.
//!   (Rule) Trait: Has [Ghost] Type.
//! [Inherited]
//!   [On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Security] (none)
//!
//! - DUAL digivolve "Purple·Black Lv.4 cost 4" = TWO single-colour OR lines (§4-24: purple Lv.4 cost 4
//!   OR black Lv.4 cost 4), NEVER `colors: &[Purple, Black]`. PLUS the special line
//!   `[Digivolve] [Phantomon]: Cost 1` — a BARE bracket, so §2-3-1-2 EXACT (`name_exact`).
//!   As the §2-3-1-3 contains field it accepted [MetalPhantomon], i.e. this card itself.
//! - [X Antibody] is a TRAIT (canonical hyphen `"X-Antibody"`); the printed type string "X Antibody"
//!   (space) is just the display. The (Rule) Trait [Ghost] goes in `rule_traits`.
//! - ＜Blocker＞: printed icon → `Property::Blocker`.
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (same body, BT5-081 idiom): the §15-7
//!   "by deleting 1 of YOUR Digimon" cost (NOTE: the text says "1 of your Digimon", NOT "other" — this
//!   Digimon itself is a legal sacrifice), THEN delete 1 opponent ≤Lv5 Digimon. A labeled yes/no gate,
//!   then pick the own sacrifice → `Op::Delete{own}`, then pick the opponent ≤Lv5 → `Op::Delete{opp}`.
//!   §15-7-4: offered whenever the cost has a candidate (any own Digimon); §15-7-5: an opponent board
//!   with no ≤Lv.5 Digimon does not withhold the offer.
//! - inherited `[On Deletion]` ＜De-Digivolve 1＞ on an opponent Digimon (§16-12 `Op::DeDigivolve{max:1}`):
//!   fires when the CARRIER (this card or one above its buried box) is deleted; optionally
//!   (mandatory if a target exists) de-digivolve 1 opponent Digimon. `ActiveAt::Inherited`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_073::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt20_073::DELETE_OPP_PICK;
use crate::decision::prompt::catalog::bt20_073::DELETE_OWN_GATE;
use crate::decision::prompt::catalog::bt20_073::DELETE_OWN_PICK;

/// `[On Play]`/`[When Digivolving]`: "by deleting 1 of your Digimon" (this card IS a legal sacrifice —
/// the text says "1 of your Digimon", not "other"), then delete 1 opponent ≤Lv5 Digimon.
const ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DELETE_OWN_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let own_cands = ctx.all_digimons(Filter::your_digimon());
            // §15-7-4: only the cost (a Digimon of yours to sacrifice) decides whether to offer. §15-7-5:
            // whether the opponent has a ≤Lv.5 Digimon is read in the continuation.
            if own_cands.is_empty() {
                return Vec::new();
            }
            own_cands
        },
        prompt: &DELETE_OWN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(
            match ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(5),
                false,
                &DELETE_OPP_PICK,
            )? {
                Some(opp) => Outcome::Sequence(vec![Op::Delete { iid: opp }]),
                None => Outcome::Nothing,
            },
        )
    }),
});

/// Inherited `[On Deletion]` ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-073",
    name: "メタルファントモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Purple, Black]).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Phantomon]: Cost 1.
        DigivolveReq {
            cost: 1,
            name_exact: Some("ファントモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    rule_traits: &["ゴースト型"],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【消滅時】相手のデジモン1体を≪退化1≫。",
                "【消滅時】將對方1隻數碼寶貝《退化1》。",
                "【消灭时】将对方的1只数码宝贝《退化1》。",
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
                "[On Play] [When Digivolving] By deleting 1 of your Digimon, delete 1 of your opponent's level 5 or lower Digimon.",
                "【登場時】【進化時】自分のデジモン1体を消滅させることで、Lv.5以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅我方1隻的數碼寶貝，並消滅對方1隻Lv.5以下的數碼寶貝。",
                "【登场时】【进化时】可消灭我方的1只数码宝贝，并消灭对方1只等级不高于Lv.5的数码宝贝。",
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
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUR4: CardDef = CardDef {
        number: "T-PUR4",
        name: "Pur4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A p1 [Main] attacker that deletes a friendly carrier (drives a real deletion → inherited box).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // Champion carrier on top of MetalPhantomon's inherited box (the digivolve target for OPP5's stack).
    static OPP_CHAMP: CardDef = CardDef {
        number: "T-OC",
        name: "OppChampmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn dual_lines_blocker_ghost_and_xantibody() {
        assert!(
            CARD.digivolve.iter().take(2).all(|r| r.colors.len() <= 1),
            "two single-colour OR lines"
        );
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            CARD.rule_traits.contains(&"ゴースト型"),
            "[Ghost] (Rule) Trait"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "[X-Antibody] trait (hyphen)"
        );
    }

    // [When Digivolving]: by deleting 1 of your Digimon, delete 1 opponent ≤Lv5 Digimon.
    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting 1 of your Digimon" cost was not
    // executed ⇒ the opponent's ≤Lv.5 Digimon is NOT deleted.
    #[test]
    fn an_evaded_sacrifice_withholds_the_opponent_deletion() {
        let reg = Registry::new(vec![&CARD, &PUR4, &EVADER, &OPP5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PUR4"]));
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[0].hand = vec!["BT20-073".into()];
        g.players[0].deck = vec!["T-PUR4".into(); 2];
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    panic!("no target may be asked when the cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 30, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: the cost was not executed ⇒ the opponent's Digimon survives"
        );
    }

    #[test]
    fn on_digivolving_deletes_own_to_delete_opp() {
        let reg = Registry::new(vec![&CARD, &PUR4, &OPP5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PUR4"])); // the digivolve source (→ MetalPhantomon)
        g.players[0].battle.push(inst(2, &["T-PUR4"])); // the friendly sacrifice (any own Digimon)
        g.players[0].hand = vec!["BT20-073".into()];
        g.players[0].deck = vec!["T-PUR4".into(); 2];
        g.players[1].battle.push(inst(10, &["T-OPP5"])); // an opponent ≤Lv5 Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // sacrifice the friendly
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // delete the opponent ≤Lv5
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the own sacrifice was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent ≤Lv5 Digimon was deleted"
        );
    }

    // box0 [On Play] (same body as box1): by deleting 1 of your Digimon, delete 1 opponent ≤Lv5
    // Digimon, via a real play.
    #[test]
    fn on_play_deletes_own_to_delete_opp() {
        let reg = Registry::new(vec![&CARD, &OPP5]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-073".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent ≤Lv5 Digimon was deleted"
        );
    }

    // §15-7-5: with no opponent ≤Lv.5 Digimon the sacrifice gate is still offered, and saying yes
    // really deletes the chosen friendly Digimon.
    #[test]
    fn the_sacrifice_gate_is_offered_with_no_le5_opponent() {
        static OPP6: CardDef = CardDef {
            number: "T-OPP6",
            name: "Opp6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PUR4, &OPP6]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-PUR4"])); // the sacrifice
        g.players[0].hand = vec!["BT20-073".into()];
        g.players[1].battle.push(inst(10, &["T-OPP6"])); // Lv.6 — outside the benefit's reach
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DELETE_OWN_GATE)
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
                        == Some(&DELETE_OWN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the sacrifice gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost was really paid"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 opponent is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // Inherited [On Deletion]: when the carrier (MetalPhantomon's box buried) is deleted, ＜De-Digivolve 1＞
    // an opponent Digimon (a 2-card opponent stack loses its top).
    #[test]
    fn inherited_on_deletion_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_CHAMP, &DELETER, &OPP5]);
        let mut g = base();
        g.turn = 1; // p1's turn — p1's [Main] effect deletes p0's carrier
        g.turn_count = 7;
        // p0's MetalPhantomon buried under a carrier → its inherited [On Deletion] is live.
        g.players[0].battle.push(inst(1, &["BT20-073", "T-OC"]));
        // p1's opponent Digimon to de-digivolve (2-card stack: Lv4 over a Lv4 base).
        g.players[1].battle.push(inst(10, &["T-OC", "T-OPP5"]));
        g.players[1].battle.push(inst(20, &["T-DEL"])); // the deleter
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The deleter targets p0's carrier (iid 1); the inherited box then picks the opp to de-dig.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp survives de-dig");
        assert_eq!(
            opp.stack().len(),
            1,
            "＜De-Digivolve 1＞ trashed the top digivolution card"
        );
    }
    /// The `[Special Digivolution Condition]` bracket is BARE, so it is a §2-3-1-2 EXACT
    /// name (`name_exact`), never the §2-3-1-3 "in its name" contains field. [MetalPhantomon] is this card's own name — the old contains read let a second copy satisfy
    /// its own `[Phantomon]: Cost 1` line.
    ///
    /// Both fixtures are off-colour and off-level for the printed line, so the special line is the
    /// only one that can accept them — which is what makes the second assertion mean "the name
    /// criterion rejected it" and not "some other line happened not to match".
    #[test]
    fn special_line_reads_an_exact_name_not_a_contains() {
        static EXACT_SRC: CardDef = CardDef {
            number: "T-EX",
            name: "ファントモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static CONTAINS_SRC: CardDef = CardDef {
            number: "T-CT",
            name: "メタルファントモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EXACT_SRC, &CONTAINS_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-EX"]));
        g.players[0].battle.push(inst(2, &["T-CT"]));
        g.players[0].hand = vec!["BT20-073".into()];
        g.players[0].deck = vec!["T-EX".into(), "T-EX".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an exact [Phantomon] satisfies the bare bracket"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "[MetalPhantomon] only CONTAINS the bracketed name, so no line accepts it"
        );
    }
}
