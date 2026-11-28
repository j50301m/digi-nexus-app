//! EX6-055 DanDevimon（ダンデビモン） — Purple Digimon, Lv.6, DP 11000, play cost 11, Mega, Virus, [Fallen Angel].
//! Digivolve: Purple Lv.5: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Delete 1 of your opponent's level 5 or lower Digimon. If this
//!     effect didn't delete, they trash 1 card in their hand.
//!   [Your Turn] While your opponent has 5 or fewer cards in their hand, this Digimon gains
//!     ＜Rush＞ and ＜Security A. +1＞.
//! [Inherited] (none)
//! [Security] (none)
//!
//! Q&A references: Q3788.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_055::DELETE_PICK;
use crate::decision::prompt::catalog::ex6_055::OPP_TRASH_PICK;

/// `[On Play]`/`[When Digivolving]` shared body: delete 1 opponent Lv.5-or-lower Digimon; if this
/// effect did not ACTUALLY delete (no candidate, or the chosen one survived — Q3788 family), the
/// opponent trashes 1 card from their hand.
fn on_play_when_digivolving(ctx: &Ctx) -> RunResult {
    // "Delete 1 of your opponent's level 5 or lower Digimon" — mandatory when a target exists.
    let target =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &DELETE_PICK)?;
    delete_or_else(ctx, target, |ctx| {
        // "If this effect didn't delete, they trash 1 card in their hand." The OPPONENT chooses
        // which card (§4-16 "they trash"): the opponent is BOTH chooser and owner of the picked
        // hand card.
        let opp = 1 - ctx.controller;
        let hand_len = ctx.game.hand_len(opp);
        if hand_len == 0 {
            return Ok(Outcome::Nothing);
        }
        let picked = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 1, 1, &OPP_TRASH_PICK)?;
        Ok(Outcome::Sequence(vec![Op::TrashFromHand {
            player: opp,
            indices: picked,
        }]))
    })
}

/// `[Your Turn]` `Scope::This`: while the opponent has ≤5 cards in hand, grant ＜Rush＞ +
/// ＜Security Attack +1＞. Reads only the opponent's STATIC hand size (no keyword/DP board read).
fn rush_seca_while_opp_low_hand_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    let opp_hand = pctx.game.hand_len(opp);
    opp_hand <= 5
}

pub static CARD: CardDef = CardDef {
    number: "EX6-055",
    name: "ダンデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] Delete 1 of your opponent's level 5 or lower Digimon. If this effect didn't delete, they trash 1 card in their hand.",
            "【登場時】【進化時】Lv.5以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手は相手の手札を1枚破棄する。",
            "【登場時】【進化時】消滅對方1隻Lv.5以下的數碼寶貝。若以此效果沒有消滅數碼寶貝，對方廢除對方手牌1張。",
            "【登场时】【进化时】消灭对方1只等级不高于Lv.5的数码宝贝。若通过此效果没有消灭对方的数码宝贝，则对方丢弃其1张手牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_digivolving(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: rush_seca_while_opp_low_hand_condition,
            grants: &[
                Modifier::Keyword(Property::Rush),
                Modifier::Keyword(Property::SecurityAttack(1)),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FOE_L5: CardDef = CardDef {
        number: "T-F5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_L6: CardDef = CardDef {
        number: "T-F6",
        name: "Foesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 50;
        g
    }

    // [On Play]: a Lv.5 opponent Digimon is deletable (Lv.6 is out); the else (opponent trash) does
    // NOT run when the delete succeeds.
    #[test]
    fn on_play_deletes_level_5_or_lower() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE_L5, &FOE_L6, &JUNK]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX6-055".into()];
        g.players[1].battle.push(inst(10, &["T-F5"]));
        g.players[1].battle.push(inst(11, &["T-F6"]));
        g.players[1].hand = vec!["T-JUNK".into(), "T-JUNK".into()];
        // Digivolve DanDevimon onto the Lv.5 base to fire [When Digivolving].
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv.5 qualifies"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 Digimon deleted"
        );
        assert_eq!(
            c.players[1].hand.len(),
            2,
            "no opponent trash — the delete succeeded"
        );
    }

    // [On Play] (effect index 0) END-TO-END off a from-hand play: the Lv.5 opponent is deleted and
    // the else-branch hand trash does NOT fire.
    #[test]
    fn on_play_deletes_level5_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE_L5, &FOE_L6, &JUNK]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX6-055".into()];
        g.players[1].battle.push(inst(10, &["T-F5"])); // Lv.5 → deletable
        g.players[1].battle.push(inst(11, &["T-F6"])); // Lv.6 → never a target
        g.players[1].hand = vec!["T-JUNK".into(), "T-JUNK".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 opponent survives"
        );
        assert_eq!(
            c.players[1].hand.len(),
            2,
            "the else-branch hand trash did NOT fire — the effect deleted"
        );
        assert_eq!(c.memory, 12 - 11, "the printed play cost was paid");
    }

    // [On Play] else-branch: no Lv.5-or-lower target → the opponent trashes 1 card in hand.
    #[test]
    fn on_play_else_opponent_trashes_when_no_target() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE_L6, &JUNK]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX6-055".into()];
        g.players[1].battle.push(inst(11, &["T-F6"])); // only a Lv.6 → no valid target
        g.players[1].hand = vec!["T-JUNK".into(), "T-JUNK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 survives (never a target)"
        );
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "the opponent trashed 1 card (else branch)"
        );
    }

    // (Q3788's family): the only Lv.≤5 opponent Digimon can't be deleted by effects —
    // the pick is still mandatory, the deletion is prevented, and "this effect didn't delete" is
    // read from the applied report ⇒ the opponent trashes 1 card in their hand.
    #[test]
    fn opponent_trashes_a_hand_card_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(5),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IMMUNE, &FOE_L6, &JUNK]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX6-055".into()];
        g.players[1].battle.push(inst(10, &["T-IMM"])); // Lv.5 → eligible, but immune
        g.players[1].battle.push(inst(11, &["T-F6"])); // Lv.6 → never a target
        g.players[1].hand = vec!["T-JUNK".into(), "T-JUNK".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Iids(vec![10]),   // the mandatory delete pick — the immune Lv.5
                Answer::Indices(vec![0]), // the opponent's own hand-trash pick (else branch)
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "the target was chosen but not deleted ⇒ the opponent trashed 1 hand card"
        );
        assert_eq!(c.players[1].trash, vec!["T-JUNK".to_string()]);
    }

    // [Your Turn] grant: opponent ≤5 hand → DanDevimon has ＜Rush＞ + ＜Security Attack +1＞ on YOUR
    // turn; with 6+ opponent hand cards it has neither; the grant is gone on the opponent's turn.
    #[test]
    fn rush_seca_gated_on_opp_hand_and_turn() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        // Opponent has 5 cards → grant live on our turn.
        let mut g = base_game();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX6-055"]));
        g.players[1].hand = vec!["T-JUNK".into(); 5];
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Rush),
            "≤5 hand → ＜Rush＞ on your turn"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "≤5 hand → ＜Security Attack +1＞ on your turn"
        );
        // Opponent draws to 6 → grant off.
        g.players[1].hand.push("T-JUNK".into());
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Rush),
            "6 hand → no ＜Rush＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "6 hand → no ＜Security Attack +1＞"
        );
        // Back to 5 but the opponent's turn → [Your Turn] gate off.
        g.players[1].hand.pop();
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Rush),
            "opponent's turn → grant off"
        );
    }
}
