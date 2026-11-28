//! BT21-054 Shotmon（ショットモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / Game / [Shooting].
//! Digivolve: Black Lv.2: Cost 0. PLUS [Special Digivolution Condition] [Digivolve] Lv.2 w/[Three
//!   Musketeers] in text or w/[Appmon] trait: Cost 0.
//! [Effect]
//!   [On Play] By trashing 1 card with the [Appmon] or [Three Musketeers] trait from any of your
//!     Digimon's digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//!   [Link DP] +2000 DP
//! [Link Effect]
//!   ＜Link＞ [Appmon] trait: Cost 1
//!   [When Linking] Delete 1 of your opponent's Digimon with a play cost of 3 or less.
//! [Security] (none)
//!
//! References: Q4557, §15-7, §15-7-5, §2-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_054::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt21_054::LINK_DELETE;
use crate::decision::prompt::catalog::bt21_054::TRASH_GATE;
use crate::decision::prompt::catalog::bt21_054::TRASH_PICK;

/// "a card with the [Appmon] or [Three Musketeers] trait" (the TRAIT, not "in text").
fn appmon_or_3m_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt21_054::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt21_054::TRAIT_EXACT_2.matches(&d)
}

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.all_digimons(Filter::your_digimon()),
        accept: Some(appmon_or_3m_trait),
        count: CostCardCount::Exact(1),
        prompt: &TRASH_PICK,
        auto_all: true,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        // Effect: ＜De-Digivolve 1＞ a chosen opponent Digimon. §15-7-2 / §15-8-3-7: the targets
        // are read, and chosen, on the post-cost board.
        let opp = ctx.all_digimons(Filter::opponent_digimon());
        if opp.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(opp, 1, 1, &DEDIGIV_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }]))
    }),
});

fn when_linking_delete(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(3));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &LINK_DELETE)?
            .first()
        {
            Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT21-054",
    name: "ショットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Three Musketeers] in text: Cost 0.
        DigivolveReq {
            level: Some(2),
            in_text: Some(TextToken::ThreeMusketeers),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Appmon] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["アプモン"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SHOOTING],
    attribute: Attribute::Game,
    form: Form::AppStandard,
    link_dp: 2000,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 card with the [Appmon] or [Three Musketeers] trait from any of your Digimon's digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】自分のデジモンの進化元から、特徴に「アプモン」/「三銃士」を持つカード1枚を破棄することで、相手のデジモン1体を≪退化1≫。",
                "【登場時】從我方數碼寶貝的進化元中，廢除1張擁有「APP獸」/「三槍手」特徵的卡片，並將對方1隻數碼寶貝《退化1》。",
                "【登场时】可从我方数码宝贝的进化源中，丢弃1张拥有“应用兽”/“三枪手”特征的卡牌，并将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] Delete 1 of your opponent's Digimon with a play cost of 3 or less.",
                "【リンク時】登場コスト3以下の相手のデジモン1体を消滅させる。",
                "【連線時】消滅對方1隻登場消耗值3以下的數碼寶貝。",
                "【链接时】消灭对方1只登场费用不高于3的数码宝贝。",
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
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APPMON_DV: CardDef = CardDef {
        number: "T-APP",
        name: "Appcard",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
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

    #[test]
    fn when_linking_deletes_le_cost3() {
        static HOST54: CardDef = CardDef {
            number: "T-H54",
            name: "Host54mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        static OPP_COST5: CardDef = CardDef {
            number: "T-OC5",
            name: "OppCost5",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST54, &OPP_BASE, &OPP_COST5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-H54"])); // an [Appmon] host
        g.players[0].hand = vec!["BT21-054".into()]; // Shotmon as a link card
        g.players[1].battle.push(inst(10, &["T-OB"])); // cost-3 — deletable
        g.players[1].battle.push(inst(11, &["T-OC5"])); // cost-5 — NOT deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the cost-3 opponent is offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-3 opponent deleted when Shotmon got linked"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-5 opponent survives"
        );
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::ThreeMusketeers) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アプモン"] && r.cost == 0)
        );
        assert!(
            crate::TextRef::test_family(crate::TextFamily::ThreeMusketeers).matches(&CARD),
            "054 is whitelisted as [3M]-in-text"
        );
    }

    // [On Play]: trash an [Appmon] dv under-card from your Digimon → ＜De-Digivolve 1＞ an opponent.
    #[test]
    fn on_play_trash_dv_then_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &APPMON_DV, &TOP, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-054".into()];
        // Your Digimon: a top over an [Appmon] under-card (the trash-cost source).
        g.players[0].battle.push(inst(1, &["T-APP", "T-TOP"]));
        g.players[0].deck = vec!["T-OB".into()];
        // Opponent: Lv.4 over Lv.3 → De-Digivolve 1 peels its top.
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                == vec!["T-TOP".to_string()],
            "the [Appmon] under-card was trashed (cost)"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .stack()
                .len(),
            1,
            "opponent ＜De-Digivolve 1＞'d to its base"
        );
    }

    // §15-7-5: with no opponent Digimon to ＜De-Digivolve＞ the trash gate is still offered, and
    // saying yes really trashes the [Appmon] under-card.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &APPMON_DV, &TOP, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-054".into()];
        g.players[0].battle.push(inst(1, &["T-APP", "T-TOP"]));
        g.players[0].deck = vec!["T-OB".into()];
        // p1 has no Digimon — the benefit has no candidate.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert!(saw_gate, "the trash gate was offered with an empty benefit");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-TOP".to_string()]),
            "the cost was really paid (the [Appmon] under-card was trashed)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // effect — including its own side's cost (Q1923) — from trashing a card of its own name.
    static GUARDED_APP: CardDef = CardDef {
        number: "T-GAPP",
        name: "Guardappmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("Guardappmon") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    // §15-7-2: the only [Appmon] under-card is guarded, so the trash cost cannot be paid — the
    // ＜De-Digivolve＞ target is never asked for.
    #[test]
    fn a_guarded_under_card_never_asks_for_a_dedigivolve_target() {
        let reg = Registry::new(vec![&CARD, &GUARDED_APP, &TOP, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-054".into()];
        g.players[0].battle.push(inst(1, &["T-GAPP", "T-TOP"]));
        g.players[0].deck = vec!["T-OB".into()];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut labels: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.as_ref().map(|l| l.en.to_string());
            let kind = d.kind.selection_kind().clone();
            if let Some(l) = label {
                labels.push(l);
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !labels.iter().any(|l| l == DEDIGIV_PICK.en.as_ref()),
            "no ＜De-Digivolve＞ target pick when the trash cost cannot be paid: {labels:?}"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .stack()
                .len(),
            2,
            "the opponent's stack is untouched"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .iter()
                .any(|x| x == "T-GAPP"),
            "the guarded under-card stayed"
        );
    }
}
