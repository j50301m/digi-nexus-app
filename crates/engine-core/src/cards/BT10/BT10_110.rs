//! BT10-110 Seiken Meppa（聖拳滅破） — White Option, play cost 3, [Royal Knight].
//! Effect: While you have a Digimon with [Royal Knight] in its traits in play, you may use this card
//!         without meeting its color requirements.
//!         [Main] Unsuspend 1 of your Digimon. Then, if that Digimon is [Jesmon GX], activate 1 of its
//!         [When Digivolving] effects.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! Whole-card ownership. Boxes:

use crate::card_query::catalog::bt10_110 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_110::UNSUSPEND_PICK;

/// "a Digimon with [Royal Knight] in its traits" — the §A7 TRAIT STRING.
fn royal_knight(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt10_110::TRAIT_EXACT_1.matches(&d)
}

/// `color_waiver`: while the controller has a [Royal Knight]-trait field Digimon, waive the colour.
fn rk_in_play(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        royal_knight(d)
    })
}

fn main_seiken(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: iid.clone() }],
        move |ctx, _| {
            // The chosen Digimon is the fixed reference; its name is read after Unsuspend.
            // This is independent processing even if Unsuspend made no change.
            Ok(
                if top_card_def(ctx.game, ctx.registry, iid.clone())
                    .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
                {
                    Outcome::Sequence(vec![Op::ActivateEffectBox {
                        invocation: EffectInvocation {
                            as_this_effect: None,

                            all_boxes: false,
                            under_card: None,
                            optional: false,
                        },
                        target_iid: iid,
                        when: When::WhenDigivolving,
                        include_under: false,
                        only_bottom: false,
                        only_top_under: false,
                    }])
                } else {
                    Outcome::Nothing
                },
            )
        },
    ))
}

fn security_add_self(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-110",
    name: "聖拳滅破",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::ROYAL_KNIGHT],
    color_waiver: Some(rk_in_play),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Unsuspend 1 of your Digimon. Then, if that Digimon is [Jesmon GX], activate 1 of its [When Digivolving] effects.",
                "【メイン】自分のデジモン1体をアクティブにする。その後、そのデジモンが「ジエスモンGX」なら、そのデジモンの【進化時】効果1つを発揮させる。",
                "【主要】將我方1隻數碼寶貝置為活動狀態。之後，若該數碼寶貝為「傑斯獸GX」，發揮該數碼寶貝的1項【進化時】效果。",
                "【主要】将我方的1只数码宝贝转换为活跃状态。此后，若该数码宝贝为“杰斯兽GX”，发动该数码宝贝的1个【进化时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_seiken(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Royal Knight]-trait Digimon — the colour-waiver / unsuspend target.
    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    // A [Jesmon GX]-named Digimon whose single [When Digivolving] box DRAWS 1 (the M5 canary).
    static GX: CardDef = CardDef {
        number: "T-GX",
        name: "ジエスモンGX",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // color_waiver: a [Royal Knight] Digimon waives the White requirement.
    #[test]
    fn color_waiver_with_royal_knight() {
        use crate::legal_actions;
        // A purely RED [Royal Knight] Digimon (no white) — the waiver still applies.
        static REDRK: CardDef = CardDef {
            number: "T-RRK",
            name: "エグザモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(14),
            traits: &[crate::TypeTrait::ROYAL_KNIGHT],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &REDRK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-110".into()];
        g.players[0].battle.push(inst(1, "T-RRK", false));
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "[Royal Knight] Digimon waives the white colour requirement"
        );
    }

    // [Main]: unsuspend a non-Jesmon-GX Digimon → only the unsuspend happens (no box invoke).
    #[test]
    fn main_unsuspends_non_gx_no_box() {
        let reg = Registry::new(vec![&CARD, &RK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-110".into()];
        g.players[0].battle.push(inst(1, "T-RK", true)); // suspended RK (not Jesmon GX)
        g.players[0].deck = vec!["T-RK".into(); 3];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "unsuspended"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before,
            "no [When Digivolving] box invoked (not Jesmon GX)"
        );
    }

    // [Main]: unsuspend a [Jesmon GX] → M5 invokes its single [When Digivolving] box (draws 1).
    #[test]
    fn main_unsuspends_gx_and_invokes_when_digivolving() {
        let reg = Registry::new(vec![&CARD, &GX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-110".into()];
        g.players[0].battle.push(inst(1, "T-GX", true)); // suspended Jesmon GX (RK → colour waiver)
        g.players[0].deck = vec!["T-GX".into(); 3];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "unsuspended"
        );
        assert_eq!(
            deck_before - c.players[0].deck.len(),
            1,
            "the invoked [When Digivolving] box drew 1 (M5)"
        );
    }

    // [Security]: add this card to the owner's hand.
    #[test]
    fn security_adds_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &RK]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-RK", false)); // p1 attacker
        g.players[0].security = vec!["BT10-110".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|x| x == "BT10-110"),
            "[Security] added the Option to hand"
        );
    }
}
