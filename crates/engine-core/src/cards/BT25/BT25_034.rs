//! BT25-034 Angemon（エンジェモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Angel]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   When effects trash this card from the security stack, you may play 1 level 4 or lower
//!     [Angel] or [Iliad] trait card from your hand without paying the cost.
//!   ＜Ascension＞ (When this Digimon is deleted, you may place this card as the top security
//!     card.)
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! Security: (none)
//! (ja) このカードがセキュリティから効果で破棄されたとき、自分の手札から、特徴「天使型」/「イリアス」
//!   を持つLv.4以下のカード1枚をコストを支払わず登場できる。≪天昇≫（このデジモンが消滅したとき、
//!   このカードをセキュリティの上に置ける） [Inherited] ≪防壁≫
//! Q&A: Q6298 — the trigger fires ONLY when this card is DIRECTLY trashed from the security
//!   stack by an effect; a reveal / search / look never activates it (the Q2518 family ruling).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_034::PLAY_GATE;

/// "1 level 4 or lower [Angel] or [Iliad] trait card": a level-less card can't satisfy a level
/// condition (Tamers/Options out) and eggs can't be played — Digimon, level ≤ 4, Angel OR Iliad.
fn angel_or_iliad_lv4_or_lower(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt25_034::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt25_034::TRAIT_EXACT_2.matches(&d))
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

pub static CARD: CardDef = CardDef {
    number: "BT25-034",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2 (colour-free line).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ANGEL,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Ascension],
    security_effects_on_effect_trash: true,
    effect_texts: &[EffectText {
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
    }],
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| security_box(ctx),
        },
    )],
    // [Inherited] ＜Barrier＞ — a role-scoped persistent grant (BT15-037 idiom).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Level-4 [Angel] — a legal free-play target.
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
    // Level-5 [Angel] — over the level cap.
    static ANGEL5: CardDef = CardDef {
        number: "T-ANGEL5",
        name: "Bigangelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    // A level-less [Iliad] Option — can never satisfy "level 4 or lower".
    static ILIAD_OPT: CardDef = CardDef {
        number: "T-ILOPT",
        name: "Iliadoption",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ILIAD],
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
    // [Main]: an EFFECT trashes the controller's own top security card.
    static SELF_SEC_TRASHER: CardDef = CardDef {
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
    // [Main]: deletes the opponent's iid-10 Digimon by effect (the ＜Ascension＞ probe).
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

    // An effect trashes Angemon from security → the optional free play: gate yes → pick the
    // Lv.4 [Angel] (the Lv.5 and the level-less Option are not candidates) → it enters free.
    #[test]
    fn effect_trash_from_security_plays_lv4_angel_free() {
        let reg = Registry::new(vec![&CARD, &ANGEL4, &ANGEL5, &ILIAD_OPT, &SELF_SEC_TRASHER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-SECTRASH"]));
        g.players[0].security = vec![SecCard::down("BT25-034".into())];
        g.players[0].hand = vec!["T-ANGEL4".into(), "T-ANGEL5".into(), "T-ILOPT".into()];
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
        let d = e.decision().expect("card pick");
        match d.kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-ANGEL4".to_string()],
                    "only the Lv.4 [Angel] qualifies (Lv.5 over cap; a level-less card never satisfies a level condition)"
                );
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "BT25-034"),
            "the trashed card stays in the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ANGEL4")),
            "the Lv.4 [Angel] was played"
        );
        assert_eq!(c.memory, 8, "played without paying the cost");
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "only the played card left the hand"
        );
    }

    // No legal hand candidate → no prompt at all.
    #[test]
    fn effect_trash_with_no_candidate_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &ANGEL5, &ILIAD_OPT, &SELF_SEC_TRASHER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-SECTRASH"]));
        g.players[0].security = vec![SecCard::down("BT25-034".into())];
        g.players[0].hand = vec!["T-ANGEL5".into(), "T-ILOPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle,
            "no eligible card → the whole optional is skipped"
        );
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|t| t == "BT25-034"));
        assert_eq!(c.players[0].hand.len(), 2, "nothing was played");
    }

    // ＜Ascension＞: deleted on the field (by an opponent effect) → the engine offers the
    // trash→security-top placement; accepting places it face down on the OWNER's security top.
    #[test]
    fn ascension_places_deleted_card_on_own_security_top() {
        let reg = Registry::new(vec![&CARD, &DELETER, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DELETER"]));
        g.players[1].battle.push(inst(10, &["BT25-034"]));
        // A pre-existing card so "top" (Vec tail) is distinguishable.
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "＜Ascension＞ asks the owner"
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10), "deleted");
        assert!(
            !c.players[1].trash.iter().any(|t| t == "BT25-034"),
            "left the trash"
        );
        assert_eq!(c.players[1].security.len(), 2);
        let top = c.players[1].security.last().expect("security top");
        assert_eq!(
            top.card, "BT25-034",
            "placed on TOP of the OWNER's security"
        );
        assert!(!top.faceup, "placed face down (§3-1-3-5)");
    }

    // ＜Ascension＞ declined: the card stays in the trash.
    #[test]
    fn ascension_declined_stays_in_trash() {
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DELETER"]));
        g.players[1].battle.push(inst(10, &["BT25-034"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[1].trash.iter().any(|t| t == "BT25-034"));
        assert!(c.players[1].security.is_empty());
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
