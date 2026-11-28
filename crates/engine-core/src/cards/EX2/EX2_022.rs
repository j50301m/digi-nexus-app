//! EX2-022 Antylamon（アンティラモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Holy Beast]·[Deva], Data.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect:
//!   If you have [Shu-Chong Wong] in play, your [Lopmon] can digivolve into this card in your hand
//!             for a digivolution cost of 3, ignoring its digivolution requirements.
//!   [When Attacking] [Once Per Turn] You may trash the top card of your security stack to unsuspend
//!             this Digimon.
//! Inherited: (none)
//! Security: (none)
//! (ja) 自分の「李小春」がいる間、自分の「ロップモン」は手札のこのカードに進化条件を無視して進化コスト3で
//!      進化できる。【アタック時】［ターンに1回］自分のセキュリティを上から1枚破棄することで、この
//!      デジモンをアクティブにする。
//! Q&A: Q3313 — the conditional digivolve line is available even when it's an EFFECT that
//!      digivolves your Digimon (it's a printed alternate line on the in-hand target, not gated to
//!      the manual digivolve action).
//!
//! References: §15-7.

use crate::card_query::catalog::ex2_022 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_022::UNSUSPEND_GATE;

fn is_shu_chong_wong(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.matches_name(&query::PRINTED_1)
}

/// N6 condition: "while you have [Shu-Chong Wong] in play".
fn shu_chong_wong_in_play(c: &PersistentCtx) -> bool {
    controls_field_card(c.game, c.registry, c.controller, is_shu_chong_wong)
}

const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        if ctx.game.security_len(ctx.controller) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX2-022",
    name: "アンティラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        // Bare "[Lopmon]" = §2-3-1-2 EXACT name. Matched by `sim/digivolve.rs` via `name_is`, so
        // an `also_named` holder qualifies — but "Lopmon (X Antibody)" (BT16-067) does NOT: its
        // "(X Antibody)" is part of the printed name, and §2-3-1-4 covers `ACE` only.
        from_name: Some("ロップモン"),
        from_name_contains: None,
        from_pred: None,
        cost: 3,
        condition: shu_chong_wong_in_play,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] You may trash the top card of your security stack to unsuspend this Digimon.",
            "【アタック時】［ターンに1回］自分のセキュリティを上から1枚破棄することで、このデジモンをアクティブにする。",
            "【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，此數碼寶貝置為活動狀態。",
            "【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Lopmon] (Lv.3) — the conditional digivolve source. NOT a valid printed-line source (the
    // printed line wants Yellow Lv.4), so the ONLY way it digivolves into Antylamon is the N6 line.
    static LOPMON: CardDef = CardDef {
        number: "T-LOP",
        name: "ロップモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SHU: CardDef = CardDef {
        number: "T-SHU",
        name: "李小春",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // N6: with [Shu-Chong Wong] in play, a [Lopmon] digivolves into the in-hand Antylamon for cost 3
    // (ignoring the printed Yellow-Lv.4 requirement).
    #[test]
    fn lopmon_digivolves_into_antylamon_with_shu() {
        let reg = Registry::new(vec![&CARD, &LOPMON, &SHU, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, "T-LOP")); // the Lopmon source
        g.players[0].battle.push(on_field(2, "T-SHU")); // Shu-Chong Wong in play
        g.players[0].hand = vec!["EX2-022".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the conditional cost-3 line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().map(String::as_str)),
            Some(Some("EX2-022")),
            "Lopmon digivolved into Antylamon"
        );
    }

    // N6 negative: WITHOUT [Shu-Chong Wong], the [Lopmon] line is unavailable, so the Lv.3 Lopmon
    // (which doesn't satisfy the printed Yellow-Lv.4 line) can't digivolve into Antylamon at all.
    #[test]
    fn lopmon_cannot_digivolve_without_shu() {
        let reg = Registry::new(vec![&CARD, &LOPMON, &SHU, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, "T-LOP"));
        g.players[0].hand = vec!["EX2-022".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        // No legal line → the digivolve is a no-op.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 10, "nothing paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().map(String::as_str)),
            Some(Some("T-LOP")),
            "Lopmon stayed (no legal digivolve without Shu-Chong Wong)"
        );
    }

    // The `from_name` half is a §2-3-1-2 BARE bracket, so the real BT16-067
    // "Lopmon (X Antibody)" is NOT a [Lopmon] — even WITH Shu-Chong Wong in play the line does not
    // open for it. Worth an engine test specifically: nothing in THIS file calls `name_is`; the
    // comparison lives in the shared `sim/digivolve.rs`, which is exactly why a card-file grep for
    // `name_is(` missed this reader when the alias was removed. (BT16-067 is Purple/Green Lv.3, so
    // it cannot satisfy the printed Yellow-Lv.4 line either — the assertion is unconfounded.)
    #[test]
    fn lopmon_x_antibody_is_not_a_bare_bracket_lopmon() {
        use crate::cards::card_bt16_067::CARD as LOPMON_X;
        // Engine first, so a re-implanted alias fails HERE (on observable behaviour)
        // instead of short-circuiting on the name assertions moved below.
        let reg = Registry::new(vec![&CARD, &LOPMON_X, &SHU, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, "BT16-067")); // the X form as the source
        g.players[0].battle.push(on_field(2, "T-SHU")); // Shu-Chong Wong IS in play
        g.players[0].hand = vec!["EX2-022".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle,
            "no legal line → the digivolve is a no-op"
        );
        let c = e.committed();
        assert_eq!(c.memory, 10, "nothing paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().map(String::as_str)),
            Some(Some("BT16-067")),
            "the X form stayed — it is not a [Lopmon]"
        );

        assert!(
            !crate::test_name_is(&LOPMON_X, "ロップモン"),
            "exact name does not match"
        );
        assert!(
            crate::test_name_contains(&LOPMON_X, "ロップモン"),
            "but §2-3-1-3 still would"
        );
        assert_eq!(
            CARD.conditional_digivolve_from[0].from_name,
            Some("ロップモン"),
            "the line is keyed on the bare bracket"
        );
    }

    // box0 [When Attacking][OPT]: trashing the security top unsuspends this Digimon.
    #[test]
    fn when_attacking_trashes_security_to_unsuspend() {
        let reg = Registry::new(vec![&CARD, &LOPMON, &FILLER]);
        let mut g = base();
        let mut atk = on_field(1, "EX2-022");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                _ if label.as_ref() == Some(&UNSUSPEND_GATE) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "own security top was trashed as the cost"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Antylamon was unsuspended (did not stay suspended from attacking)"
        );
    }
}
