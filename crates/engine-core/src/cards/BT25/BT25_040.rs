//! BT25-040 MagnaAngemon（ホーリーエンジェモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Archangel]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3.
//! [Effect]
//!   When effects trash this card from the security stack, you may play 1 level 4 or lower
//!     [Angel] or [Iliad] trait card from your hand without paying the cost.
//!   ＜Ascension＞ (When this Digimon is deleted, you may place this card as the top security
//!     card.)
//!   [On Play] [When Digivolving] By trashing your top or bottom security card, 1 of your
//!     opponent's Digimon gets -8000 DP until their turn ends.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When your security stack is removed from, 1 of your opponent's
//!     Digimon gets -4000 DP for the turn.
//! [Security] (none)
//! Q&A: Q6309 — the security-trash trigger fires ONLY when this card is DIRECTLY trashed from the
//!   security stack by an effect; a reveal / search / look never activates it. Q6310 — the
//!   [Security]-first / turn-player-first simultaneous ordering follows §15-4.
//!
//! References: Q2518, §13, §15-7, §15-7-4, §15-7-5, §15-8-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_040::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt25_040::INHERITED_DEBUFF_PICK;
use crate::decision::prompt::catalog::bt25_040::MODE_BOTTOM_SECURITY;
use crate::decision::prompt::catalog::bt25_040::MODE_TOP_SECURITY;
use crate::decision::prompt::catalog::bt25_040::PLAY_GATE;
use crate::decision::prompt::catalog::bt25_040::TRASH_GATE;
use crate::decision::prompt::catalog::bt25_040::TRASH_WHERE;

/// "1 level 4 or lower [Angel] or [Iliad] trait card": a level-less card can't satisfy a level
/// condition (Tamers/Options out) and eggs can't be played — Digimon, level ≤ 4, Angel OR Iliad.
fn angel_or_iliad_lv4_or_lower(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt25_040::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt25_040::TRAIT_EXACT_2.matches(&d))
}

/// The `When::Security` box, reached via `security_effects_on_effect_trash`:
/// - effect-trash chain (`Event::SecurityRemoved` carrier): the optional free play from hand.
/// - §13 reveal-check (`_` arm): no printed `[Security]` effect → no-op.
fn security_box(ctx: &ActivationCtx) -> RunResult {
    match &ctx.event {
        Event::SecurityRemoved { .. } => play_one_card_from_zones_gated(
            ctx,
            &[Zone::Hand],
            angel_or_iliad_lv4_or_lower,
            &PLAY_GATE,
        ),
        _ => Ok(Outcome::Nothing),
    }
}

/// `[On Play]/[When Digivolving]`: by trashing your top or bottom security card, one opponent
/// Digimon gets -8000 DP until their turn ends.
static DEBUFF_BY_SECURITY_TRASH_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashOwnSecurityEnd {
        may_decline: false,
        prompt: &TRASH_WHERE,
        top_label: &MODE_TOP_SECURITY,
        bottom_label: &MODE_BOTTOM_SECURITY,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -8000,
            duration: Duration::UntilNextTurn,
        }]))
    }),
});

/// Inherited `[All Turns][OPT]`: when YOUR security stack is removed from → 1 opponent Digimon
/// gets -4000 DP for the turn.
fn debuff_on_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &INHERITED_DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -4000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT25-040",
    name: "ホーリーエンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ARCHANGEL,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Ascension],
    security_effects_on_effect_trash: true,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing your top or bottom security card, 1 of your opponent's Digimon gets -8000 DP until their turn ends.",
                "【登場時】【進化時】自分のセキュリティを上か下から1枚破棄することで、相手のターン終了まで、相手のデジモン1体をDP-8000。",
                "【登場時】【進化時】從我方安全區上面或下面廢除1張卡片，在對方回合結束前，對方1隻數碼寶貝的DP值-8000。",
                "【登场时】【进化时】可丢弃我方安防区最上方或最下方的1张卡牌，直到对方的回合结束为止，对方1只数码宝贝的DP-8000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、ターン終了まで、相手のデジモン1体をDP-4000。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from the security stack, you may play 1 level 4 or lower [Angel] or [Iliad] trait card from your hand without paying the cost.",
                "このカードがセキュリティから効果で破棄されたとき、自分の手札から、特徴「天使型」/「イリアス」を持つLv.4以下のカード1枚をコストを支払わず登場できる。",
                "這張卡片因效果而從安全區中被廢除時，從我方手牌中，1張擁有「天使型」/「伊利亞斯」特徵Lv.4以下的卡片不需耗費消耗值即可登場。",
                "当此卡牌因效果从安防区中被丢弃时，可以从我方的手牌中，不支付费用登场1张拥有“天使型”/“伊利亚斯”特征且等级不高于Lv.4的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_box(ctx),
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DEBUFF_BY_SECURITY_TRASH_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DEBUFF_BY_SECURITY_TRASH_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| debuff_on_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL4: CardDef = CardDef {
        number: "T-ANGEL4",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL2: CardDef = CardDef {
        number: "T-FILL2",
        name: "Fill2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // [Main]: an EFFECT trashes the controller's own top security card.
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-SECTRASH",
        name: "Sectrashtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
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
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // [Main]: deletes the Digimon iid 10 by effect (the ＜Ascension＞ probe).
    static DELETER: CardDef = CardDef {
        number: "T-DELETER",
        name: "Deletetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g
    }

    // Q6309/Q2518: an effect trashing MagnaAngemon from security → the optional free play.
    #[test]
    fn effect_trash_from_security_plays_lv4_angel_free() {
        let reg = Registry::new(vec![&CARD, &ANGEL4, &SEC_TRASHER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-SECTRASH"]));
        g.players[0].security = vec![SecCard::down("BT25-040".into())];
        g.players[0].hand = vec!["T-ANGEL4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision()
                .and_then(|d| d.prompt.processing_label.clone().or(d.prompt.label.clone())),
            Some(PLAY_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|t| t == "BT25-040"));
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ANGEL4")),
            "the Lv.4 [Angel] was played free"
        );
        assert_eq!(c.memory, 8, "without paying the cost");
    }

    // ＜Ascension＞: deleted on the field → optional trash→security-TOP placement (engine hook).
    #[test]
    fn ascension_places_deleted_card_on_own_security_top() {
        let reg = Registry::new(vec![&CARD, &DELETER, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DELETER"]));
        g.players[1].battle.push(inst(10, &["BT25-040"]));
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10), "deleted");
        assert_eq!(
            c.players[1].security.last().map(|s| s.card.as_str()),
            Some("BT25-040"),
            "placed on TOP of the OWNER's security"
        );
    }

    // [On Play]: pay the BOTTOM security card → -8000 until their turn ends. The own-security
    // trash also feeds any removed-listeners (none live here).
    #[test]
    fn on_play_trashes_bottom_security_for_minus_8000() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL, &FILL2]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-040".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL2".into()),
        ];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // pay gate
        assert_eq!(
            e.answer_choice(Answer::Number(1)),
            StepResult::AwaitDecision
        ); // bottom
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 8 - 7, "play cost 7 paid");
        assert_eq!(
            c.players[0]
                .security
                .iter()
                .map(|s| s.card.as_str())
                .collect::<Vec<_>>(),
            vec!["T-FILL2"],
            "the BOTTOM card (index 0) was trashed"
        );
        assert!(c.players[0].trash.iter().any(|t| t == "T-FILL"));
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            15000 - 8000,
            "-8000 until their turn ends"
        );
    }

    // [When Digivolving] (effect index 2): digivolving into MagnaAngemon also pays a security
    // card for -8000 DP.
    #[test]
    fn when_digivolving_trashes_bottom_security_for_minus_8000() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP, &FILL, &FILL2]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT25-040".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL2".into()),
        ];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Number(1)))),
                Answer::Iids(vec![20]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .security
                .iter()
                .map(|s| s.card.as_str())
                .collect::<Vec<_>>(),
            vec!["T-FILL2"],
            "the BOTTOM card (index 0) was trashed"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            15000 - 8000,
            "-8000 until their turn ends"
        );
    }

    // §15-7-4/-5: no opponent Digimon → the gate is still offered; answering yes really trashes
    // the security card and the debuff is simply skipped.
    #[test]
    fn the_trash_gate_is_offered_without_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-040".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&TRASH_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to debuff");
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the cost was really paid — the security card was trashed"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Inherited (buried): an effect removing from the own security → -4000 for the turn.
    #[test]
    fn inherited_debuffs_on_own_security_removal() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL, &SEC_TRASHER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-SECTRASH"]));
        g.players[0].battle.push(inst(5, &["BT25-040", "T-OPP"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            15000 - 4000,
            "the inherited box debuffed -4000 for the turn"
        );
    }
}
