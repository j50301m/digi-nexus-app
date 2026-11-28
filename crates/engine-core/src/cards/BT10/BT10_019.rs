//! BT10-019 Greymon（グレイモン） — Blue Digimon, Lv.4, DP 4000, play cost 4, Champion, Virus, [Dinosaur]/[Blue Flare].
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 2 cards with [Blue Flare] in their
//!         traits among them to your hand. Place the rest at the bottom of your deck in any order. If
//!         you have a [Kiriha Aonuma] in play, you may return 1 [MetalGreymon] from your trash to your
//!         hand instead.
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has [Blue Flare] in its traits and your
//!            opponent has 2 or more Digimon in play, unsuspend this Digimon.
//! Security: (none)
//!
//! - `[On Play]`: Q1946 — WITH a [Kiriha Aonuma] in play you CHOOSE one of two modes (reveal-and-add
//!   OR return [MetalGreymon]); without, you only get the reveal-and-add. The return mode is offered
//!   only when a [MetalGreymon] is actually in the trash. The reveal-add (Q1947) adds AS MANY as
//!   possible up to 2 ("up to 2" mass picks, label only) with the rest to the deck BOTTOM
//!   (the owned reveal batch).
//!
//! References: §16.

use crate::card_query::catalog::bt10_019 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_019::ADD_BLUE_FLARE;
use crate::decision::prompt::catalog::bt10_019::MODE_PROMPT;
use crate::decision::prompt::catalog::bt10_019::MODE_RETURN;
use crate::decision::prompt::catalog::bt10_019::MODE_REVEAL;
use crate::decision::prompt::catalog::bt10_019::RETURN_PICK;
fn has_blue_flare(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt10_019::TRAIT_EXACT_1.matches(&d)
}

fn controls_kiriha(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
    })
}

fn metalgreymon_trash_indices(ctx: &Ctx) -> Vec<usize> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_METALGREYMON.matches(&d))
        })
        .map(|(i, _)| i)
        .collect()
}

fn reveal_add_blue_flare(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Q1947 "add as many as possible": add exactly min(count, 2) — mandatory, no decline (the
            // player only CHOOSES which when more than 2 [Blue Flare] are among the revealed cards;
            // forced when ≤2 qualify). `min == max` so a 1- or 2-match set auto-resolves with no prompt.
            let cap = reveal.iter().filter(has_blue_flare).count().min(2) as u8;
            let to_hand_offsets = pick_cards_from_revealed_where(
                ctx,
                &reveal,
                has_blue_flare,
                cap,
                cap,
                &ADD_BLUE_FLARE,
            )?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn on_play(ctx: &Ctx) -> RunResult {
    // Q1946: with a [Kiriha Aonuma] AND a [MetalGreymon] in trash, choose one mode or the other.
    let mg = metalgreymon_trash_indices(ctx);
    if controls_kiriha(ctx) && !mg.is_empty() {
        let mode = ctx.pick_mode_prompt(&[&MODE_REVEAL, &MODE_RETURN], &MODE_PROMPT)?;
        if mode == 1 {
            // Return mode: pick 1 [MetalGreymon] from the trash.
            let opts: Vec<CardId> = mg
                .iter()
                .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
                .collect();
            let chosen = ctx.pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?;
            let Some(&pos) = chosen.first() else {
                return Ok(Outcome::Nothing);
            };
            let Some(&trash_idx) = mg.get(pos) else {
                return Ok(Outcome::Nothing);
            };
            return Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: ctx.controller,
                zone: CardZone::Trash,
                indices: vec![trash_idx],
            }]));
        }
    }
    reveal_add_blue_flare(ctx)
}

fn inherited_when_attacking_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [Blue Flare]" — read the CARRIER's current top.
    if !top_card_def(ctx.game, ctx.registry, &me).is_some_and(|d| has_blue_flare(&d)) {
        return Ok(Outcome::Nothing);
    }
    // "and your opponent has 2 or more Digimon in play".
    if ctx.all_digimons(Filter::opponent_digimon()).len() < 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-019",
    prints_save: true,
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::BLUE_FLARE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)",
                "【消滅時】≪セーブ≫（このカードを自分のテイマーの下に置ける）",
                "【消滅時】《儲存》（可將這張卡片放置在我方馴獸師下面）",
                "【消灭时】《保存》（可以将此卡牌置于我方驯兽师的下方）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 4 cards of your deck. Add 2 cards with [Blue Flare] in their traits among them to your hand. Place the rest at the bottom of your deck in any order. If you have a [Kiriha Aonuma] in play, you may return 1 [MetalGreymon] from your trash to your hand instead.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「ブルーフレア」を持つカード2枚を手札に加える。残りは好きな順番でデッキの下に戻す。自分の「蒼沼キリハ」がいるとき、代わりに自分のトラッシュから、「メタルグレイモン」1枚を手札に戻せる。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中2張擁有「Blue Flare」特徵的卡片加入手牌。其餘卡片依任意順序放回卡組下面。場上存在我方的「蒼沼桐葉」時，則可替換成從我方廢卡區中，將1張「機械暴龍獸」放回手牌。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中2张拥有“蓝色闪耀”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。当我方的场上存在“苍沼切羽”时，可以改为从我方的废弃区中将1张“机械暴龙兽”放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has [Blue Flare] in its traits and your opponent has 2 or more Digimon in play, unsuspend this Digimon.",
                "【アタック時】[ターンに1回]このデジモンが特徴に「ブルーフレア」を持ち、相手のデジモンが2体以上いるとき、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］此數碼寶貝擁有「Blue Flare」特徵，且場上存在對方的數碼寶貝2隻以上時，此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]当此数码宝贝拥有“蓝色闪耀”特征，且对方的场上存在2只或更多数码宝贝时，将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| save_on_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BF: CardDef = CardDef {
        number: "T-BF",
        name: "Blueフレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KIRIHA: CardDef = CardDef {
        number: "T-KIR",
        name: "蒼沼キリハ",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MG: CardDef = CardDef {
        number: "T-MG",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] reveal mode: top 4 has 2 [Blue Flare] → add both, rest to deck bottom (no Kiriha).
    // [On Play] fires on a play from hand (NOT on digivolution, §8-1).
    #[test]
    fn on_play_reveals_and_adds_two_blue_flare() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BF, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT10-019".into()];
        // top→down: BF, BF, PLAIN, PLAIN.
        g.players[0].deck = vec!["T-PL".into(), "T-PL".into(), "T-BF".into(), "T-BF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { options, .. } => {
                    let n = options.len().min(2);
                    e.answer_choice(Answer::Indices((0..n).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-BF").count(),
            2,
            "added 2 [Blue Flare]"
        );
    }

    // [On Play] with a [Kiriha Aonuma] + a [MetalGreymon] in trash → choose the return mode.
    #[test]
    fn on_play_kiriha_can_return_metalgreymon() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &KIRIHA, &MG, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(2, &["T-KIR"]));
        g.players[0].hand = vec!["BT10-019".into()];
        g.players[0].trash = vec!["T-MG".into()];
        g.players[0].deck = vec!["T-PL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // return mode
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MG"),
            "MetalGreymon returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-MG"),
            "left the trash"
        );
    }

    static TAMER: CardDef = CardDef {
        number: "T-TM19",
        name: "Tamermon19",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A tiny activator that deletes iid 1 (stand-in for an opponent's deletion effect).
    static DELETER: CardDef = CardDef {
        number: "T-DEL19",
        name: "Deletermon19",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [On Deletion] <Save>: may place this card under one of your Tamers.
    #[test]
    fn on_deletion_save_places_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT10-019"]));
        g.players[0].battle.push(inst(2, &["T-TM19"]));
        g.players[0].battle.push(inst(3, &["T-DEL19"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(tamer.stack().iter().any(|x| x == "BT10-019"));
    }

    // inherited [When Attacking]: [Blue Flare] carrier + opp has 2 Digimon → unsuspend self.
    #[test]
    fn inherited_unsuspends_when_attacking() {
        let reg = Registry::new(vec![&CARD, &BF, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        // Greymon buried under a [Blue Flare] Lv.4 carrier (so inherited box + carrier top has Blue Flare).
        g.players[0].battle.push(inst(1, &["BT10-019", "T-BF"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "unsuspended after attacking"
        );
    }
}
