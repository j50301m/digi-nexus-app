//! EX7-072 Seventh Fascination（セブンス・ファシネイト） — Purple Option, play cost 7, [Seven Great Demon Lords].
//! [Effect]
//!   [Trash] [Your Turn] When any of your Digimon digivolve into [Lilithmon (X Antibody)], by
//!     returning this card to the bottom of the deck, activate this card's [Main] effects.
//!   [Main] Until the end of your opponent's turn, give all of their Digimon "[End of Your Turn]
//!     Delete 1 of your Digimon."
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Delete 1 of your opponent's unsuspended Digimon.
//!
//! References: Q3871, Q3872, Q5728, Q5729.

use crate::card_query::catalog::ex7_072 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_072::GRANT_DELETE_PICK;
use crate::decision::prompt::catalog::ex7_072::SEC_DELETE_PICK;
use crate::decision::prompt::catalog::ex7_072::TRASH_RETURN_GATE;

/// The shared [Main] payload: grant ALL opponent Digimon the granted `[End of Your Turn] Delete 1 of
/// your Digimon` body until the opponent's turn ends. No target → nothing to grant.
fn main_grant_all(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: Some(("EX7-072".into(), 2)),
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

/// effect[0] `[Trash][Your Turn]` reactor: when one of YOUR Digimon digivolves into
/// [Lilithmon (X Antibody)], return THIS trash card to the deck bottom and run [Main].
const TRASH_REACTOR_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // [Your Turn].
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        // "one of YOUR Digimon digivolves into [Lilithmon (X Antibody)]" — the digivolving instance is
        // controller-owned and its NEW top is EX7-061 (alias-aware).
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let into_lilithmon_x = ctx
            .game
            .battle(ctx.controller)
            .find(|i| i.iid() == iid)
            .and_then(|i| top_card_def(ctx.game, ctx.registry, i.iid()))
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1));
        if !into_lilithmon_x {
            return false;
        }
        // Confirm THIS copy is still in the controller's trash (Q5728 — it acts from the trash).
        let Some(_idx) = ctx.source_trash_index() else {
            return false;
        };
        // §15-7-4: returning this card is an optional processing condition — the player chooses.

        // Cost: return THIS card to the deck bottom. Then run the [Main] mass grant.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnThisTrashToDeck { bottom: true }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            if let Outcome::Sequence(mut v) = main_grant_all(ctx)? {
                ops.append(&mut v);
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// effect[2] GRANTED body (`ActiveAt::Granted`, `When::EndOfTurn`): the recipient (an opponent
/// Digimon carrying this grant) deletes 1 of ITS OWNER's Digimon — ONLY at the end of that owner's
/// turn ("[End of Your Turn]" from the owner's view; Q3872: the effect belongs to the recipient's
/// owner, so `ctx.controller` is that owner and `Filter::your_digimon()` reads their side).
fn granted_delete_your_digimon(ctx: &Ctx) -> RunResult {
    // "[End of Your Turn]" = the end of the recipient owner's turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if let Some(victim) =
        ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_DELETE_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]));
    }
    Ok(Outcome::Nothing)
}

/// effect[3] `[Security]`: delete 1 of your opponent's unsuspended Digimon.
fn security_delete_unsuspended(ctx: &Ctx) -> RunResult {
    if let Some(victim) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &SEC_DELETE_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-072",
    name: "セブンス・ファシネイト",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's unsuspended Digimon.",
                "【セキュリティ】アクティブ状態の相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻活動狀態的數碼寶貝。",
                "【安防】消灭对方1只活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Until the end of your opponent's turn, give all of their Digimon \"[End of Your Turn] Delete 1 of your Digimon.\"",
                "【メイン】相手のターン終了まで、相手のデジモン全てに「【自分のターン終了時】自分のデジモン1体を消滅させる。」の効果を与える。",
                "【主要】在對方回合結束前，造成對方全數數碼寶貝「【我方回合結束時】消滅我方1隻數碼寶貝。」的效果。",
                "【主要】直到对方的回合结束为止，给与对方的所有数码宝贝“【我方的回合结束时】消灭我方的1只数码宝贝。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] Delete 1 of your Digimon.",
                "【自分のターン終了時】自分のデジモン1体を消滅させる。",
                "【我方回合結束時】消滅我方1隻數碼寶貝。",
                "【我方的回合结束时】消灭我方的1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [Your Turn]",
                "[トラッシュ]【自分のターン】",
                "［廢卡區］【我方回合】",
                "[废弃区]【我方的回合】",
            )),
            text: PromptText::new(
                "[Trash] [Your Turn] When any of your Digimon digivolve into [Lilithmon (X Antibody)], by returning this card to the bottom of the deck, activate this card's [Main] effects.",
                "[トラッシュ]【自分のターン】自分のデジモンが「リリスモンX抗体」に進化したとき、このカードをデッキの下に戻すことで、このカードの【メイン】効果を発揮する。",
                "［廢卡區］【我方回合】我方數碼寶貝進化成「莉莉絲獸X抗體」時，將這張卡片放回卡組下面，並發揮這張卡片的【主要】效果。",
                "[废弃区]【我方的回合】当我方的数码宝贝进化成“莉莉丝兽X抗体”时，可将此卡牌放回到卡组最下方，并发动此卡牌的【主要】效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_REACTOR_STAGES,
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant_all(ctx),
        }),
        // effect_idx 2 = the GRANTED [End of Your Turn] Delete-1-of-your body (ActiveAt::Granted keeps
        // it out of the printed sweeps; it fires only once installed onto an opponent Digimon).
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_delete_your_digimon(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete_unsuspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The named digivolve result (EX7-061 Lilithmon (X Antibody)) — a real digivolve line so an
    // actual `Action::Digivolve` can reach it.
    static LILITH_X: CardDef = CardDef {
        number: "EX7-061",
        name: "リリスモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A DIFFERENT Lv.6 purple digivolve result, NOT named Lilithmon — the "wrong target" control.
    static OTHER6: CardDef = CardDef {
        number: "T-OTH6",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A plain Lv.5 purple source both Lv.6 targets above digivolve from.
    static PURPLE5: CardDef = CardDef {
        number: "T-PU5",
        name: "Purple5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [Main] via a real UseOption: mass-grant ALL opponent Digimon the granted body.
    #[test]
    fn main_grants_all_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP, &MINE]);
        let mut g = base_game();
        g.memory = 10; // above the use cost of 7
        // §4-22: a Purple field Digimon so the color requirement to USE this Purple Option is met.
        g.players[0].battle.push(inst(1, &["T-MINE"], false));
        g.players[0].hand = vec!["EX7-072".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        g.players[1].battle.push(inst(21, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        let c = e.committed();
        for iid in [20, 21] {
            assert!(
                player_view(c, 0, &reg)
                    .expect("board query settles")
                    .field_effects
                    .iter()
                    .any(|e| e.affected == vec![1]
                        && e.granted_effect
                            .as_ref()
                            .is_some_and(|r| r.card == "EX7-072")),
                "iid {iid} is covered by the opposing-side grant"
            );
        }
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX7-072"),
            "used Options are trashed (§9-1-5)"
        );
    }

    // The granted body via a real Pass: at the end of the RECIPIENT OWNER's turn, delete 1 of THAT
    // owner's Digimon. The grant is placed directly on the recipient's `installed` (mirroring how the
    // real [Main] mass-grant would have materialized it) so this test isolates JUST the granted body.
    #[test]
    fn granted_body_deletes_one_of_owners_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.turn = 1; // the recipient owner's (player 1's) turn is the one ending
        let mut recipient = inst(30, &["T-OPP"], false);
        recipient.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            source: "EX7-072".into(),
            effect_idx: 2,
            expires: crate::DurationData::ThisTurn,
            granter: Some(0),
            granted_source: None,
        });
        g.players[1].battle.push(recipient);
        g.players[1].battle.push(inst(31, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[Answer::Iids(vec![31])]);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 31),
            "1 of the recipient owner's OWN Digimon was deleted"
        );
    }

    // REVERT-PROOF: the SAME granted board does NOTHING when the OTHER player's turn ends instead
    // ([End of Your Turn] only fires for the recipient owner's own turn, Q3872).
    #[test]
    fn granted_body_skips_on_other_turn() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.turn = 0; // player 0's turn ends, NOT the recipient owner's (player 1's)
        let mut recipient = inst(30, &["T-OPP"], false);
        recipient.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            source: "EX7-072".into(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
            granter: Some(0),
            granted_source: None,
        });
        g.players[1].battle.push(recipient);
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[]);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 30),
            "the recipient's own Digimon is untouched — the granted body did not fire"
        );
    }

    // The {Trash}[Your Turn] reactor via a real Digivolve: on your turn, your Digimon digivolving
    // into [Lilithmon (X Antibody)] returns this trash card to the deck bottom and runs the [Main]
    // mass grant against the opponent's Digimon.
    #[test]
    fn trash_reactor_fires_on_digivolve_into_lilithmon_x() {
        let reg = Registry::new(vec![&CARD, &OPP, &LILITH_X, &PURPLE5]);
        let mut g = base_game();
        g.turn = 0; // your turn
        g.memory = 10; // above the printed purple Lv.5 line's cost of 5
        g.players[0].battle.push(inst(1, &["T-PU5"], false));
        g.players[0].hand = vec!["EX7-061".into()];
        g.players[0].deck = vec!["T-OPP".into()]; // §8-1-3 bonus draw
        g.players[0].trash = vec!["EX7-072".into()];
        // An opponent Digimon to receive the grant.
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(true)], // §15-7-4: accept the return-to-deck-bottom cost
        );
        let c = e.committed();
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX7-072"),
            "the cost paid: this trash card left the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("EX7-072"),
            "…and returned to the deck bottom"
        );
        assert!(
            player_view(c, 0, &reg)
                .expect("board query settles")
                .field_effects
                .iter()
                .any(|e| e.affected == vec![1]
                    && e.granted_effect
                        .as_ref()
                        .is_some_and(|r| r.card == "EX7-072")),
            "the Main grants the opposing side"
        );
    }

    // §15-7-4: returning this card from the trash is the player's choice — declining the labeled gate
    // leaves it in the trash and grants nothing.
    #[test]
    fn declining_the_trash_reactor_gate_keeps_the_card_in_the_trash() {
        let reg = Registry::new(vec![&CARD, &OPP, &LILITH_X, &PURPLE5]);
        let mut g = base_game();
        g.turn = 0;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-PU5"], false));
        g.players[0].hand = vec!["EX7-061".into()];
        g.players[0].deck = vec!["T-OPP".into()];
        g.players[0].trash = vec!["EX7-072".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&TRASH_RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the return-to-deck cost was offered as a gate");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX7-072"),
            "declined → this card stays in the trash"
        );
        assert!(
            !player_view(c, 0, &reg)
                .expect("board query settles")
                .field_effects
                .iter()
                .any(|e| e.affected == vec![1]
                    && e.granted_effect
                        .as_ref()
                        .is_some_and(|r| r.card == "EX7-072")),
            "declined → no grant"
        );
    }

    // REVERT-PROOF: digivolving into a NON-Lilithmon-X card does not fire the {Trash} reactor — the
    // card stays in the trash and the opponent's Digimon receives no grant.
    #[test]
    fn trash_reactor_skips_wrong_digivolve() {
        let reg = Registry::new(vec![&CARD, &OPP, &OTHER6, &PURPLE5]);
        let mut g = base_game();
        g.turn = 0;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-PU5"], false)); // digivolves into T-OTH6, NOT Lilithmon (X)
        g.players[0].hand = vec!["T-OTH6".into()];
        g.players[0].deck = vec!["T-OPP".into()]; // §8-1-3 bonus draw
        g.players[0].trash = vec!["EX7-072".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX7-072"),
            "no trigger when the digivolve target is not [Lilithmon (X Antibody)] — stays in the trash"
        );
        assert!(
            !player_view(c, 0, &reg)
                .expect("board query settles")
                .field_effects
                .iter()
                .any(|e| e.affected == vec![1]
                    && e.granted_effect
                        .as_ref()
                        .is_some_and(|r| r.card == "EX7-072")),
            "the opponent's Digimon received no grant"
        );
    }

    // [Security]: revealed off the defender's security stack, deletes 1 of the ATTACKING player's
    // unsuspended Digimon (the attacker itself gets suspended on declaration, so the bystander is the
    // only remaining candidate).
    #[test]
    fn security_deletes_unsuspended_attacker_side_digimon() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = base_game();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["T-MINE"], false)); // the attacker
        g.players[0].battle.push(inst(2, &["T-MINE"], false)); // the bystander — the delete target
        g.players[1].security = vec!["EX7-072".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the bystander (the only unsuspended own-side Digimon) was deleted"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the Option security card was checked and consumed"
        );
    }
}
