//! BT19-098 King Device（キング・デヴァイス） — Option / Purple / use cost 4 / [Device].
//! [Effect]
//!   While you don't have [King Device] in the battle area, you may ignore this card's color
//!   requirements.
//!   When this card is trashed from the battle area, place 1 [Device] trait Option card with a use
//!   cost of 3 from your trash in the battle area.
//!   [Main] Place 1 [Device] trait Option card with a use cost of 3 from your trash in the battle
//!   area. Then, place this card in the battle area.
//! [Inherited] (none)
//! [Security] [Security] You may place 1 Option card with the [Device] trait from your hand in the
//!   battle area. Then, add this card to the hand.

use crate::card_query::catalog::bt19_098 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_098::PLACE_HAND_PICK;
use crate::decision::prompt::catalog::bt19_098::PLACE_TRASH_PICK;

/// "[King Device]" — the named card the colour-waiver looks for in the battle area.
fn is_king_device(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1)
}

/// While you have no [King Device] in the battle area, ignore this card's colour requirements.
fn waiver(pctx: &PersistentCtx) -> bool {
    !controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        is_king_device(d)
    })
}

/// "1 [Device] trait Option card with a use cost of 3" in the controller's trash — an Option-card
/// (`card_type == Option` ⇒ `play_cost` IS its use cost) carrying the [Device] trait at cost 3.
fn device_usecost3(ctx: &Ctx, d: &impl CardTraits) -> bool {
    d.is_option_card()
        && ctx
            .option_use_cost(ctx.controller, CardZone::Trash, d)
            .equal_to(3)
        && crate::card_query::catalog::bt19_098::TRAIT_EXACT_1.matches(&d)
}

/// Place 1 [Device] use-cost-3 Option from the trash into the battle area (mandatory pick; empty if
/// none in the trash). Shared by effect[0] (when-trashed) and effect[1] (`[Main]`).
fn place_device3_from_trash(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| device_usecost3(ctx, &d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Vec::new());
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&(index, _)) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &PLACE_TRASH_PICK)?
        .first()
        .and_then(|&j| cands.get(j))
    else {
        return Ok(Vec::new());
    };
    Ok(vec![Op::PlaceOptionFromTrashInBattle {
        player: ctx.controller,
        index,
    }])
}

/// `When::OptionTrashedFromBattle` (self-in-trash): place a [Device] use-cost-3 Option from trash.
fn on_option_trashed(ctx: &Ctx) -> RunResult {
    let Event::OptionTrashedFromBattle { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.owner == ctx.controller) {
        return Ok(Outcome::Nothing); // "this card" = YOUR Option trashed (broadcast scoped via owner)
    }
    Ok(Outcome::Sequence(place_device3_from_trash(ctx)?))
}

/// On-use `[Main]`: place a [Device] use-cost-3 Option from trash, then keep THIS card in battle.
fn main_place(ctx: &Ctx) -> RunResult {
    let mut ops = place_device3_from_trash(ctx)?;
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// `[Security]`: optionally place a [Device] Option from hand in battle, then add this card to hand.
fn security_place_then_add(ctx: &Ctx) -> RunResult {
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.is_option_card()
                    && crate::card_query::catalog::bt19_098::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect();
    let mut ops: Vec<Op> = Vec::new();
    // "you may place 1 [Device] Option from hand" — labeled yes/no gate, then a mandatory pick.
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        if let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &PLACE_HAND_PICK)?
            .first()
            && let Some(&hand_index) = cands.get(pos)
        {
            ops.push(Op::PlaceOptionFromHandInBattle {
                player: ctx.controller,
                hand_index,
            });
        }
    }
    // "Then, add this card to the hand." — UNCONDITIONAL (even if the place was declined).
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-098",
    name: "キング・デヴァイス",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::DEVICE],
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Place 1 [Device] trait Option card with a use cost of 3 from your trash in the battle area. Then, place this card in the battle area.",
                "【メイン】自分のトラッシュから、特徴に「デヴァイス」を持つ使用コスト3のオプションカード1枚をバトルエリアに置く。その後、このカードをバトルエリアに置く。",
                "【主要】從我方廢卡區中，將1張擁有「裝置」特徵消耗值3的行動卡放置在戰鬥區。之後，將這張卡片放置在戰鬥區。",
                "【主要】从我方的废弃区中，将1张拥有“装置”特征且费用为3的选项卡牌置于战斗区。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may place 1 Option card with the [Device] trait from your hand in the battle area. Then, add this card to the hand.",
                "【セキュリティ】自分の手札から、特徴に「デヴァイス」を持つオプションカード1枚をバトルエリアに置ける。その後、このカードを手札に加える。",
                "【安全區】從我方手牌中，可將1張擁有「裝置」特徵的行動卡放置在戰鬥區。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌中，将1张拥有“装置”特征的选项卡牌置于战斗区。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from the battle area, place 1 [Device] trait Option card with a use cost of 3 from your trash in the battle area.",
                "このカードがバトルエリアから破棄されたとき、自分のトラッシュから、特徴に「デヴァイス」を持つ使用コスト3のオプションカード1枚をバトルエリアに置く。",
                "這張卡片從戰鬥區中被廢除時，從我方廢卡區中，將1張擁有「裝置」特徵消耗值3的行動卡放置在戰鬥區。",
                "当此卡牌从战斗区中被丢弃时，从我方的废弃区中，将1张拥有“装置”特征且费用为3的选项卡牌置于战斗区。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OptionTrashedFromBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_option_trashed(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_place(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_place_then_add(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Device] Option with use cost 3 (the place-from-trash / hand target).
    static DEVICE3: CardDef = CardDef {
        number: "T-DEV3",
        name: "クイーン・デヴァイス",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DEVICE],
        ..CardDef::EMPTY
    };
    // A non-Device Option (never a candidate).
    static PLAINOPT: CardDef = CardDef {
        number: "T-PO",
        name: "PlainOpt",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_places_device_from_trash_then_self_in_battle() {
        let reg = Registry::new(vec![&CARD, &DEVICE3, &PLAINOPT, &PURPLE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-PUR"])); // purple field (the waiver isn't needed)
        g.players[0].hand = vec!["BT19-098".into()];
        g.players[0].trash = vec!["T-PO".into(), "T-DEV3".into()]; // only T-DEV3 qualifies
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0])); // the single Device candidate
        }
        let c = e.committed();
        // The Device option is in the battle area, out of the trash.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DEV3"))
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-DEV3"));
        // King Device itself stayed in the battle area (not trashed).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-098"))
        );
    }

    #[test]
    fn trashing_in_battle_places_a_device_from_trash() {
        // N3: trash a King Device that is in the battle area → its trash reactor places a Device.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(2, &["BT19-098"]).with_effect_placement()); // King Device in battle
        g.players[0].trash = vec!["T-DEV3".into()]; // a Device use-cost-3 in the trash
        g.next_iid = 100;
        // Drive the trash directly via the engine path (a teammate-like trasher Digimon).
        static TRASHER: CardDef = CardDef {
            number: "T-TR",
            name: "Trashermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashOptionInBattle {
                                iid: ctx.game.test_reference(2),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DEVICE3, &TRASHER]);
        g.players[0].battle.push(stack_of(3, &["T-TR"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "King Device left the battle area"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DEV3")),
            "the trash reactor placed a Device from the trash"
        );
    }

    #[test]
    fn security_optionally_places_from_hand_then_adds_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &DEVICE3, &PURPLE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["T-PUR"])); // p0 attacker
        // The security card belongs to the DEFENDER (p1), so p1 owns the hand Device to place.
        g.players[1].hand = vec!["T-DEV3".into()];
        g.players[1].security = vec!["BT19-098".into()];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // yes, place from hand
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The hand Device landed in p1's battle area.
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DEV3"))
        );
        // King Device was added to p1's hand (not trashed).
        assert!(c.players[1].hand.iter().any(|x| x == "BT19-098"));
        assert!(!c.players[1].trash.iter().any(|x| x == "BT19-098"));
    }

    #[test]
    fn waiver_active_only_without_king_device_in_battle() {
        let reg = Registry::new(vec![&CARD, &DEVICE3]);
        let mut g = Game::new();
        g.next_iid = 10;
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert!(waiver(&pctx), "no King Device in battle → waiver active");
        g.players[0]
            .battle
            .push(stack_of(1, &["BT19-098"]).with_effect_placement());
        let pctx2 = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert!(!waiver(&pctx2), "a King Device in battle → waiver off");
    }
}
