//! ST13-14 BryweLudramon（ブリウエルドラモン） — Black Digimon, Lv.6, DP 12000, play cost 11, Mega,
//! [Armor]/[Legend-Arms], Data.
//! Digivolve: cost 4 from a Lv.5 Black OR Red.
//! Effect: [Your Turn][Once Per Turn] When one of your effects places a digivolution card under
//!         this Digimon, your opponent's effects can't delete this Digimon or return it to its
//!         owner's hand or deck until the end of their turn.
//!         [When Digivolving] Reveal the top 3 cards of your deck. You may play 1 Digimon card with
//!         [Legend-Arms] in its traits and a play cost of 7 or less among them without paying its
//!         memory cost. Place the rest at the bottom of your deck in any order.
//! Inherited: [Opponent's Turn] While this Digimon is [RagnaLoardmon], it isn't affected by the
//!            effects of your opponent's Digimon.
//! Security: (none)

use crate::card_query::catalog::st13_14 as query;
use crate::cards::prelude::*;

fn when_under_placed(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    match ctx.event.clone() {
        Event::UnderPlaced { host, by, .. } if host == self_iid && by == ctx.controller => {
            // "your OPPONENT's effects can't delete … or return …" — opponent-source-scoped
            // an own-side delete/return inside the window still works.
            Ok(Outcome::Sequence(vec![
                Op::GrantImmunity {
                    targets: vec![self_iid.clone()],
                    immunity: Immunity::DeletionByOpponentEffects,
                    duration: Duration::UntilNextTurn,
                },
                Op::GrantImmunity {
                    targets: vec![self_iid],
                    immunity: Immunity::ReturnByOpponentEffects,
                    duration: Duration::UntilNextTurn,
                },
            ]))
        }
        _ => Ok(Outcome::Nothing),
    }
}

fn when_digivolving_reveal(ctx: &Ctx) -> RunResult {
    reveal_then_play_one(
        ctx,
        3,
        RevealRest::DeckBottom,
        false,
        |argument_0| {
            legend_arms_digimon_le7(
                argument_0,
                &crate::card_query::catalog::st13_14::TRAIT_EXACT_1,
            )
        },
        |_| Ok(Outcome::Sequence(Vec::new())),
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST13-14",
    name: "ブリウエルドラモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::ARMOR, crate::TypeTrait::LEGEND_ARMS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Reveal the top 3 cards of your deck. You may play 1 Digimon card with [Legend-Arms] in its traits and a play cost of 7 or less among them without paying its memory cost. Place the rest at the bottom of your deck in any order.",
                "【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「Legend-Arms」を持つ登場コスト7以下のデジモンカード1枚をコストを支払わずに登場できる。残りは好きな順番でデッキの下に戻す。",
                "【進化時】從我方卡組最上面翻開3張卡片。其中1張擁有「Legend-Arms」特徵且登場消耗值7以下的數碼寶貝卡不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
                "【进化时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“Legend-Arms”特征的登场费用不高于7的数码宝贝卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your effects places a digivolution card under this Digimon, your opponent's effects can't delete this Digimon or return it to its owner's hand or deck until the end of their turn.",
                "【自分のターン】[ターンに1回]自分の効果でこのデジモンの進化元が増えたとき、次の相手のターン終了まで、このデジモンは相手の効果で消滅せず、手札、デッキに戻らない。",
                "【我方回合】［每回合1次］因我方的效果增加此數碼寶貝的進化元時，在下一個對方回合結束前，此數碼寶貝不會因對方的效果而消滅或放回手牌、卡組。",
                "【我方的回合】[每回合1次]当此数码宝贝的进化源因我方的效果而增加时，直到下个对方的回合结束为止，此数码宝贝不会因对方的效果被消灭，不会放回手牌、卡组。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_under_placed(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_reveal(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card()
                    .is_some_and(|d| d.matches_name(&query::PRINTED_1))
            },
            grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLACER: CardDef = CardDef {
        number: "T-PLACER",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceUnderAsDigivolution {
                            source: _ctx.game.test_reference(20),
                            host: _ctx.game.test_reference(10),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RAGNA: CardDef = CardDef {
        number: "T-RAGNA",
        name: "ラグナロードモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static OTHER7: CardDef = CardDef {
        number: "T-OTHER7",
        name: "Other7",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn under_placed_grants_deletion_and_return_immunity() {
        let reg = Registry::new(vec![&CARD, &SRC, &PLACER, &RAGNA, &OTHER7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(10, &["ST13-14"])); // BryweLudramon (the host)
        g.players[0].battle.push(stack_of(20, &["T-SRC"])); // source placed under it
        let mut actor = stack_of(30, &["T-PLACER"]);
        actor.played_this_turn = false;
        g.players[0].battle.push(actor);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
        let brywe = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("BryweLudramon alive");
        assert!(brywe.buffs().iter().any(|b| matches!(
            b.kind,
            BuffKind::Immune(Immunity::DeletionByOpponentEffects)
        )));
        assert!(
            brywe
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::ReturnByOpponentEffects)))
        );
    }

    // Scope (revert-proof direction): inside the window, YOUR OWN effects still delete /
    // return BryweLudramon — the printed text bars only the OPPONENT's effects. Revert the grants
    // to the unscoped `DeletionByEffects`/`ReturnByEffects` → wrongly blocked → this fails.
    #[test]
    fn own_effects_still_delete_and_return_inside_window() {
        static OWN_DELETER: CardDef = CardDef {
            number: "T-ODEL",
            name: "OwnDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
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
        static OWN_RETURNER: CardDef = CardDef {
            number: "T-ORET",
            name: "OwnReturnermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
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
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(10),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // (a) own DELETE goes through inside the window.
        let reg = Registry::new(vec![&CARD, &SRC, &PLACER, &OWN_DELETER, &OWN_RETURNER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        g.next_iid = 60;
        g.players[0].battle.push(stack_of(10, &["ST13-14"]));
        g.players[0].battle.push(stack_of(20, &["T-SRC"]));
        g.players[0].battle.push(stack_of(30, &["T-PLACER"]));
        g.players[0].battle.push(stack_of(40, &["T-ODEL"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 30 }), StepResult::Idle); // open the window
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.buffs().iter().any(|b| matches!(
                    b.kind,
                    BuffKind::Immune(Immunity::DeletionByOpponentEffects)
                ))),
            "the window is live before the own-side deletion attempt"
        );
        act_scripted(&mut e, Action::ActivateMain { iid: 40 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 10),
            "(a) YOUR OWN effect still deletes BryweLudramon inside the window"
        );
        // (b) own RETURN goes through inside the window.
        let reg2 = Registry::new(vec![&CARD, &SRC, &PLACER, &OWN_DELETER, &OWN_RETURNER]);
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 1;
        g2.memory = 8;
        g2.next_iid = 60;
        g2.players[0].battle.push(stack_of(10, &["ST13-14"]));
        g2.players[0].battle.push(stack_of(20, &["T-SRC"]));
        g2.players[0].battle.push(stack_of(30, &["T-PLACER"]));
        g2.players[0].battle.push(stack_of(50, &["T-ORET"]));
        let mut e2 = Engine::new(g2, &reg2);
        assert_eq!(e2.act(Action::ActivateMain { iid: 30 }), StepResult::Idle);
        act_scripted(&mut e2, Action::ActivateMain { iid: 50 }, &[]);
        let c2 = e2.committed();
        assert!(
            c2.players[0].battle.iter().all(|i| i.iid != 10),
            "(b) BryweLudramon left the field"
        );
        assert!(
            c2.players[0].hand.iter().any(|x| x == "ST13-14"),
            "(b) YOUR OWN effect still returns BryweLudramon to hand inside the window"
        );
    }

    // The opponent-blocked direction: with the scoped window live, the OPPONENT's delete and
    // return effects are both blocked (enforcement pinned with seeded buffs — the grant type
    // itself is pinned by the buff assertions + the own-side test above).
    #[test]
    fn opponent_effects_delete_and_return_blocked() {
        static OPP_DELETER: CardDef = CardDef {
            number: "T-XDEL",
            name: "OppDeletermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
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
        static OPP_RETURNER: CardDef = CardDef {
            number: "T-XRET",
            name: "OppReturnermon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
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
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(10),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_DELETER, &OPP_RETURNER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn (the "until the end of their turn" window)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        g.next_iid = 60;
        let mut brywe = stack_of(10, &["ST13-14"]);
        brywe.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        brywe.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByOpponentEffects),
            crate::DurationData::UntilNextTurn,
        ));
        g.players[0].battle.push(brywe);
        g.players[1].battle.push(stack_of(60, &["T-XDEL"]));
        g.players[1].battle.push(stack_of(61, &["T-XRET"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 60 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 10),
            "the OPPONENT's delete effect is blocked"
        );
        act_scripted(&mut e, Action::ActivateMain { iid: 61 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 10),
            "the OPPONENT's return effect is blocked (still on the field)"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "ST13-14"),
            "not returned to hand"
        );
    }

    static LEGEND7: CardDef = CardDef {
        number: "T-LEG7",
        name: "Legend7",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: reveal top 3, may play a [Legend-Arms]-≤7 card free, rest to
    // deck bottom.
    #[test]
    fn when_digivolving_reveals_and_plays_legend_arms() {
        let reg = Registry::new(vec![&CARD, &SRC5, &LEGEND7, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(stack_of(1, &["T-SRC5"])); // Lv.5 black digivolve source
        g.players[0].hand = vec!["ST13-14".into()];
        // deck top→bottom: §8-1-3 draw takes the very top; then reveal-3.
        g.players[0].deck = vec![
            "T-FILL".into(), // bottom
            "T-LEG7".into(), // revealed offset 1 (the candidate)
            "T-FILL".into(), // revealed offset 0
            "T-FILL".into(), // §8-1-3 digivolve draw (the very top)
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LEG7")),
            "the [Legend-Arms] ≤7 card was played for free"
        );
        assert!(
            c.players[0].deck.iter().filter(|x| *x == "T-FILL").count() >= 2,
            "the rest went to the deck bottom"
        );
    }

    #[test]
    fn inherited_opponent_digimon_immunity_only_under_ragnaloardmon_on_opp_turn() {
        let reg = Registry::new(vec![&CARD, &RAGNA, &OTHER7]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn (for p0)
        g.players[0]
            .battle
            .push(stack_of(1, &["ST13-14", "T-RAGNA"])); // under RagnaLoardmon
        g.players[0]
            .battle
            .push(stack_of(2, &["ST13-14", "T-OTHER7"])); // under a non-Ragna top
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 1, false, true);
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 2, false, false);
        let under_ragna = crate::collect_modifiers(&g, &reg, 1);
        let under_other = crate::collect_modifiers(&g, &reg, 2);
        assert!(under_ragna.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)));
        assert!(!under_other.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)));
    }
}
