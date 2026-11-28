//! BT23-030 Etemon（エテモン） — Digimon / Yellow·Black / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Puppet]/[CS].
//! Digivolve: Yellow/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Sukamon] in name or w/[CS] trait: Cost 3.
//! [Effect]
//!   ＜Alliance＞
//!   [Main] [Once Per Turn] By paying 1 cost, you may play 1 play cost 3 or lower card with
//!     [Chuumon] or [Sukamon] in its name or the [CS] trait from your hand without paying the cost.
//!     Then, 1 of your level 3 or higher Digimon gains ＜Reboot＞ and ＜Blocker＞ until your
//!     opponent's turn ends.
//! [Inherited]
//!   ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon
//!     gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//! [Security] (none)
//! Q&A: Q5273 — once the `[Main]` is declared, the "by paying 1 cost" is MANDATORY. Q5274 — the
//!   "then" half rides the PAID COST (declining the optional play still grants). Q5275 — the play
//!   pool = a ≤cost-3 card with [Chuumon]/[Sukamon] in its NAME or the [CS] TRAIT (any card type).

use crate::card_query::catalog::bt23_030 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_030::MAIN_GATE;

use crate::decision::prompt::catalog::bt23_030::GRANT_PICK;

/// Q5275: a play-cost ≤3 card with [Chuumon]/[Sukamon] in its NAME or the [CS] TRAIT (any type).
fn chuumon_sukamon_or_cs_le3(d: LiveCard<'_>) -> bool {
    d.is_play_cost_at_most(3)
        && (query::NAME_CONTAINS_1.matches(&d)
            || query::NAME_CONTAINS_SUKAMON.matches(&d)
            || crate::card_query::catalog::bt23_030::TRAIT_EXACT_1.matches(&d))
}

/// `[Main][OPT]`: pay 1 (mandatory, Q5273) → optional gated free play → mandatory Lv.3+ grant
/// (rides the cost, Q5274).
const MAIN_ONCE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::PayMemory { amount: 1 }),
    benefit: &EffectStage::Process(|ctx, _| {
        // The optional free play — a mid-run yes/no (the activation gate above already asked
        // the run's first question).
        let played = play_one_card_from_zones_step(ctx, &[Zone::Hand], chuumon_sukamon_or_cs_le3)?;
        let Outcome::Sequence(ops) = played else {
            return grant_reboot_and_blocker(ctx);
        };
        Ok(Outcome::then_sequence(ops, |ctx, _applied| {
            grant_reboot_and_blocker(ctx)
        }))
    }),
});

/// "Then, 1 of your level 3 or higher Digimon gains ＜Reboot＞ and ＜Blocker＞…" — mandatory, gated
/// only on the paid cost (Q5274), so it runs whether or not the play happened.
///
/// The pool is the LIVE board after the play. A card that really entered is an ordinary
/// Lv.3+ candidate; a play the §15-1-3 lock stopped leaves nothing extra to choose.
fn grant_reboot_and_blocker(ctx: &Ctx) -> RunResult {
    let pool: Vec<Iid> = ctx.all_digimons(Filter::your_digimon().min_level(3));
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(t) = ctx
        .pick_from_iids_prompt(pool, 1, 1, &GRANT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![t.clone()],
            keyword: Kw::Reboot,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![t],
            keyword: Kw::Blocker,
            duration: dur,
        },
    ]))
}
pub static CARD: CardDef = CardDef {
    number: "BT23-030",
    name: "エテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        // [Special Digivolution Condition] Lv.4 w/[Sukamon] in name or w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("スカモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::CS],
    properties: &[Property::Alliance],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main] [Once Per Turn]",
            "【メイン】[ターンに1回]",
            "【主要】［每回合1次］",
            "【主要】[每回合1次]",
        )),
        text: PromptText::new(
            "[Main] [Once Per Turn] By paying 1 cost, you may play 1 play cost 3 or lower card with [Chuumon] or [Sukamon] in its name or the [CS] trait from your hand without paying the cost. Then, 1 of your level 3 or higher Digimon gains ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends.",
            "【メイン】[ターンに1回]1コスト支払うことで、自分の手札から、登場コスト3以下の、名称に「チューモン」/「スカモン」を含むか特徴に「CS」を持つカード1枚をコストを支払わずに登場できる。その後、相手のターン終了まで、Lv.3以上の自分のデジモン1体は≪再起動≫と≪ブロッカー≫を得る。",
            "【主要】［每回合1次］耗費消耗值1，從我方手牌中，1張登場消耗值3以下、名稱包含「老鼠獸」/「大便獸」或擁有「CS」特徵的卡片不需耗費消耗值即可登場。之後，在對方回合結束前，我方1隻Lv.3以上的數碼寶貝獲得《再起動》和《格擋》。",
            "【主要】[每回合1次]可支付1费用，并可以从我方的手牌中，不支付费用登场1张登场费用不高于3，且名称中包含“吱吱兽（啾啾兽）”/“大便兽”或拥有“CS”特征的卡牌。此后，直到对方的回合结束为止，我方1只Lv.3或更高等级的数码宝贝获得《重启》和《阻挡者》效果。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &MAIN_ONCE_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Alliance)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS3: CardDef = CardDef {
        number: "T-CS3",
        name: "Cs3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static PRICY: CardDef = CardDef {
        number: "T-PRICY",
        name: "スカモン Deluxe",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4), // cost 4 > 3 — not a candidate despite the name
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Alliance));
        assert_eq!(CARD.digivolve.len(), 4);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("スカモン") && r.level == Some(4) && r.cost == 3),
            "w/[Sukamon] in name = name-contains line"
        );
        assert!(
            !chuumon_sukamon_or_cs_le3(LiveCard::loose(&PRICY)),
            "cost 4 > 3 excluded"
        );
        assert!(chuumon_sukamon_or_cs_le3(LiveCard::loose(&CS3)));
    }

    // [Main]: pay 1 → free-play the CS card → grant ＜Reboot＞+＜Blocker＞ (here to Etemon itself).
    #[test]
    fn main_pays_plays_and_grants() {
        let reg = Registry::new(vec![&CARD, &CS3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-030"]));
        g.players[0].hand = vec!["T-CS3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 4, "paid 1 cost (5 → 4)");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-CS3")),
            "the CS card was played for free"
        );
        assert!(crate::has_keyword(c, &reg, 1, Property::Reboot));
        assert!(crate::has_keyword(c, &reg, 1, Property::Blocker));
    }

    // Q5274: declining the optional play still pays the cost AND still grants the keywords.
    #[test]
    fn main_decline_play_still_pays_and_grants() {
        let reg = Registry::new(vec![&CARD, &CS3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-030"]));
        g.players[0].hand = vec!["T-CS3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // accept the [Main] activation gate, decline only the optional free play
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let is_main_gate =
                        e.decision().expect("d").prompt.label.as_ref() == Some(&MAIN_GATE);
                    e.answer_choice(Answer::Bool(is_main_gate))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory, 4,
            "the by-cost is mandatory once declared (Q5273)"
        );
        assert_eq!(c.players[0].hand.len(), 1, "nothing was played");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "the grant rides the paid cost, not the play (Q5274)"
        );
    }

    // §15-7-4: declining the activation gate pays no memory and grants nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &CS3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-030"]));
        g.players[0].hand = vec!["T-CS3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
        assert_eq!(c.memory, 5, "no cost was paid");
        assert_eq!(c.players[0].hand.len(), 1, "nothing was played");
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Blocker),
            "no keyword was granted"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "§15-14-1: declining spent no [Once Per Turn] use"
        );
    }

    // Blocked step 1: the §15-1-3 turn flag stops the free play, so the CS card stays in
    // hand. The grant window then offers only what is really on the board, and the mandatory grant
    // (Q5274 — it rides the cost, not the play) lands on Etemon. The old pool also held the
    // to-be-played Digimon's forecast iid; picking it while the play was blocked spent the
    // mandatory grant on nobody. Answers the LAST option, i.e. the player choosing the newcomer.
    #[test]
    fn a_blocked_play_offers_no_phantom_grant_target() {
        let reg = Registry::new(vec![&CARD, &CS3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g.cant_play_digimon_by_effect = Some(0); // §15-1-3: this play can't happen
        g.players[0].battle.push(inst(1, &["BT23-030"]));
        g.players[0].hand = vec!["T-CS3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.last().copied().into_iter().collect()))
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
            c.players[0].hand.iter().any(|x| x == "T-CS3"),
            "the play lock held: the CS card stayed in hand"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Reboot)
                && crate::has_keyword(c, &reg, 1, Property::Blocker),
            "the mandatory grant went to a Digimon that is really there"
        );
    }

    // Inherited ＜Alliance＞: a stacked carrier gains the keyword.
    #[test]
    fn inherited_alliance_grant() {
        let reg = Registry::new(vec![&CARD, &PRICY]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT23-030", "T-PRICY"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Alliance,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Alliance));
    }
}
