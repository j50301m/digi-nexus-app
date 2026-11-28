//! EX10-043 Sakusimon（サクシモン） — Digimon / Purple / Lv.4 / DP 5000 / play cost 5 / Sup./Appmon / Game /
//!   [Simulation]/[Leviathan].
//! Digivolve: 紫 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [On Play] [When Digivolving] Delete 1 of your opponent's level 3 Digimon.
//!   [All Turns] [Once Per Turn] When effects trash any of this Digimon's link cards, gain 1 memory.
//! [Link DP] +3000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect]
//!   [When Attacking] By trashing 1 of this Digimon's link cards, delete 1 of your opponent's level
//!     4 or lower Digimon.
//! Q&A:
//!   Q5123/Q5125 — the [Link Effect] cost "1 of its link cards" may be paid with Sakusimon itself or
//!     any OTHER of the host's link cards (D3 owner-picks-which).
//!   Q5124 — the [All Turns] reactor does NOT trigger on a link-SWAP (trashed-and-replaced onto an
//!     already-linked card); only on a genuine trash-to-trash — the single `Op::TrashLinks` choke
//!     that emits `Event::LinkCardsTrashed` already excludes the swap path.
//!
//! - Typed App form and attribute supply their printed traits.
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]`: delete 1 opponent level-3 Digimon
//!   (`Filter::opponent_digimon().min_level(3).max_level(3)`, EX8-056 idiom). Mandatory labeled pick;
//!   no level-3 opponent ⇒ nothing.
//! - effect[2] `[All Turns][Once Per Turn]` = NEW-1 `When::LinkCardsTrashed`: subject-keyed
//!   to THIS host, so the `run` needs no host gate — gain 1 memory
//!   (`Op::GainMemory { player: controller, delta: 1 }`). `once_per_turn: true`.
//! - `[Link Effect]` = effect[3] `When::WhenAttacking` + `ActiveAt::Link`: while Sakusimon is a link
//!   card and its HOST attacks (`ctx.self_iid` = the host), by trashing 1 of the host's link cards
//!   (`Op::TrashLinks { amount: Exact(1), picked: true }`, §15-7 cost), delete 1 opponent ≤Lv4 Digimon.
//!   §15-7-2 card-layer optionality: gated yes/no; the cost is always payable (this box lives on one
//!   of the host's link cards, so ≥1 link exists), and §15-7-5 keeps the gate on offer even with no
//!   delete target — the target is read in the continuation.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_043::ATTACK_GATE;
use crate::decision::prompt::catalog::ex10_043::DELETE_L3;
use crate::decision::prompt::catalog::ex10_043::DELETE_LE4;

/// `[On Play]`/`[When Digivolving]`: delete 1 of the opponent's level-3 Digimon.
fn delete_level3(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon().min_level(3).max_level(3);
    Ok(match ctx.pick_digimon_prompt(filter, false, &DELETE_L3)? {
        Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
        None => Outcome::Nothing,
    })
}

/// NEW-1 `[All Turns][Once Per Turn]` `When::LinkCardsTrashed` (subject-keyed to THIS host — no host
/// gate needed): gain 1 memory.
fn link_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[Link Effect] [When Attacking]`: while Sakusimon is a link card and its HOST attacks, by trashing
/// 1 of the host's link cards, delete 1 opponent ≤Lv4 Digimon.
static LINK_ATTACK_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&ATTACK_GATE),
    payment: CostPlan::One(CostPart::TrashLinks {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-7-2: the target is chosen only once the cost was actually paid.
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_LE4)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX10-043",
    name: "サクシモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SIMULATION, crate::TypeTrait::LEVIATHAN],
    attribute: Attribute::Game,
    form: Form::AppSuper,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's level 3 Digimon.",
                "【登場時】【進化時】Lv.3の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻Lv.3的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只Lv.3的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When effects trash any of this Digimon's link cards, gain 1 memory.",
                "【お互いのターン】[ターンに1回]このデジモンのリンクカードが効果で破棄されたとき、メモリー+1。",
                "【雙方回合】［每回合1次］此數碼寶貝的連線卡片因效果而被廢除時，記憶體+1。",
                "【双方的回合】[每回合1次]当此数码宝贝的链接卡牌因效果被丢弃时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing 1 of this Digimon's link cards, delete 1 of your opponent's level 4 or lower Digimon.",
                "【アタック時】このデジモンのリンクカード1枚を破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】廢除1張此數碼寶貝的連線卡片，並消滅對方1隻Lv.4以下的數碼寶貝。",
                "【攻击时】可丢弃此数码宝贝的1张链接卡牌，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_level3(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_level3(ctx),
            },
        ),
        Effect::new(
            When::LinkCardsTrashed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| link_trashed_gain_memory(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                stages: &LINK_ATTACK_DELETE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Appmon link card (has a ＜Link＞ box).
    static LINK: CardDef = CardDef {
        number: "T-LINK",
        name: "T-LINK",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        properties: &[Property::LinkPlus(1)],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] trashes link-card index 0 off battle iid 1 (drives NEW-1).
    static LINK_TRASHER: CardDef = CardDef {
        number: "T-LTRASH",
        name: "T-LTRASH",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashLinkAt {
                            iid: ctx.game.test_reference(1),
                            index: 0,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // An opponent level-4 Digimon (a [Link Effect] delete target, with DP so it can be a defender).
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "T-OPP4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.link_dp, 3000);
        assert!(
            CARD.link
                .as_ref()
                .is_some_and(|l| l.traits == ["アプモン"] && l.cost == 2)
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "アプモン"),
            "linkable as an Appmon (App Fusion feed)"
        );
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "includes the printed rainbow form route"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.app_fusion.is_empty(),
            "Sakusimon has no [App Fusion] lines"
        );
    }

    // A level-3 opponent Digimon (the delete target).
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "T-OPP3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // box #0 [On Play]: playing Sakusimon deletes 1 opponent level-3 Digimon.
    #[test]
    fn on_play_deletes_level3() {
        let reg = Registry::new(vec![&CARD, &OPP3]);
        let mut g = base();
        g.players[0].hand = vec!["EX10-043".into()];
        g.players[1].battle.push(inst(10, &["T-OPP3"], &[]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the level-3 opponent was deleted"
        );
    }

    // box #1 [When Digivolving]: digivolving into Sakusimon deletes 1 opponent level-3 Digimon.
    #[test]
    fn when_digivolving_deletes_level3() {
        // The printed line is "Purple Lv.3: Cost 2", so the source must be a purple level 3.
        static SRC2: CardDef = CardDef {
            number: "T-SRC2",
            name: "Src2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC2, &OPP3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC2"], &[])); // the digivolve source
        g.players[0].hand = vec!["EX10-043".into()];
        g.players[0].deck = vec!["T-SRC2".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP3"], &[]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the level-3 opponent was deleted by [When Digivolving]"
        );
    }

    // NEW-1: when an effect trashes one of Sakusimon's link cards, gain 1 memory.
    #[test]
    fn link_trashed_gains_memory() {
        let reg = Registry::new(vec![&CARD, &LINK, &LINK_TRASHER]);
        let mut g = base();
        let mut host = inst(1, &["EX10-043"], &["T-LINK"]);
        host.suspended = false;
        g.players[0].battle.push(host);
        g.players[0].battle.push(inst(2, &["T-LTRASH"], &[]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().is_empty()),
            "the link card was trashed"
        );
        assert_eq!(c.memory, 3 + 1, "the NEW-1 reactor gained 1 memory");
    }

    // [Link Effect] [When Att]: when the host (with Sakusimon linked) attacks, trashing 1 link card
    // deletes 1 opponent ≤Lv4 Digimon.
    #[test]
    fn link_effect_on_attack_deletes_le4() {
        let reg = Registry::new(vec![&CARD, &LINK, &OPP4]);
        let mut g = base();
        g.memory = 3; // p0's turn: positive memory
        // The Appmon host has Link +1, so Sakusimon and the spare link both survive rule checks.
        g.players[0]
            .battle
            .push(inst(1, &["T-LINK"], &["EX10-043", "T-LINK"]));
        // The opponent has a level-4 Digimon to delete + a suspended attack target (§7-1-1).
        g.players[1].battle.push(inst(10, &["T-OPP4"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&ATTACK_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // The `Op::TrashLinks { picked: true }` cost asks WHICH of the 2 links to trash.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the [When Att] trash-link gate was offered");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent level-4 Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().len() == 1),
            "exactly 1 link card was trashed as the cost"
        );
    }

    // §15-7-5: with no ≤Lv4 opponent Digimon the gate is still offered, and saying yes really
    // trashes a link card — the delete simply finds nothing.
    #[test]
    fn the_link_gate_is_offered_with_no_le4_target() {
        // A Lv.5 opponent — outside the ≤Lv4 delete range and inert as a security card.
        static SEC_TAMER: CardDef = CardDef {
            number: "T-SECT",
            name: "SecTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LINK, &OPP4, &SEC_TAMER]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-LINK"], &["EX10-043", "T-LINK"]));
        g.players[1].security = vec!["T-SECT".into(), "T-SECT".into()]; // no opposing Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&ATTACK_GATE)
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
                        == Some(&ATTACK_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().len() == 1),
            "the cost really was paid — one link card is gone"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
