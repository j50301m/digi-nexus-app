//! BT10-021 MailBirdramon（メイルバードラモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Champion, Data, [Machine]/[Blue Flare].
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [On Play] If you have a [Kiriha Aonuma] in play, you may return 1 [MetalGreymon] from your
//!         trash to your hand. If you don't have a [Kiriha Aonuma] in play, you may play 1 [Kiriha
//!         Aonuma] from your hand without paying its play cost.
//!         [On Deletion] ＜Save＞ (You may place this card under one of your Tamers.)
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has [Blue Flare] in its traits and your
//!            opponent has 2 or more Digimon in play, 1 of your opponent's Digimon can't attack or
//!            block until the end of your opponent's turn.
//! Security: (none)
//!
//! - `[On Play]`: two sequential Kiriha-presence conditions. WITH a [Kiriha Aonuma] in play → optional return of a
//!   [MetalGreymon] from the trash. Then WITHOUT → optional free play of a [Kiriha Aonuma] Tamer from hand.
//!   Each branch is a single optional "you may" (labeled yes/no gate then the pick), only offered when
//!   its candidate set is non-empty.
//!
//! - inherited `[When Attacking][Once Per Turn]`: [Blue Flare] (CARRIER top) + opponent has 2+ Digimon
//!   → restrict 1 opponent Digimon (Attack + Block) until the opponent's turn ends.
//!
//! References: §16.

use crate::card_query::catalog::bt10_021 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_021::RETURN_PICK;

use crate::decision::prompt::catalog::bt10_021::RESTRICT_PICK;

fn has_blue_flare(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt10_021::TRAIT_EXACT_1.matches(&d)
}

fn controls_kiriha(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
    })
}

fn on_play(ctx: &Ctx) -> RunResult {
    let mut first = Vec::new();
    if controls_kiriha(ctx) {
        let mg: Vec<(usize, CardId)> = ctx
            .game
            .trash(ctx.controller)
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| query::NAME_EXACT_METALGREYMON.matches(&d))
            })
            .map(|(i, c)| (i, c.clone()))
            .collect();
        if !mg.is_empty() {
            let opts = mg.iter().map(|(_, c)| c.clone()).collect();
            if let Some(&(index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
                .first()
                .and_then(|&j| mg.get(j))
            {
                first.push(Op::MoveToHand {
                    player: ctx.controller,
                    zone: CardZone::Trash,
                    indices: vec![index],
                });
            }
        }
    }
    if first.is_empty() {
        play_kiriha_after_return(ctx)
    } else {
        Ok(Outcome::then_sequence(first, move |ctx, _| {
            play_kiriha_after_return(ctx)
        }))
    }
}

fn play_kiriha_after_return(ctx: &Ctx) -> RunResult {
    if controls_kiriha(ctx) {
        return Ok(Outcome::Nothing);
    }
    let play =
        pick_free_play_from_zones_step(ctx, &[Zone::Hand], |d| query::NAME_EXACT_1.matches(&d))?;
    Ok(Outcome::Sequence(play.into_iter().collect()))
}

fn inherited_when_attacking_restrict(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !top_card_def(ctx.game, ctx.registry, me).is_some_and(|d| has_blue_flare(&d)) {
        return Ok(Outcome::Nothing);
    }
    if ctx.all_digimons(Filter::opponent_digimon()).len() < 2 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::Attack,
            duration: dur.clone(),
        },
        Op::Restrict {
            iid: target,
            restriction: Restriction::Block,
            duration: dur,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-021",
    prints_save: true,
    name: "メイルバードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::BLUE_FLARE],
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
                "[On Play] If you have a [Kiriha Aonuma] in play, you may return 1 [MetalGreymon] from your trash to your hand. If you don't have a [Kiriha Aonuma] in play, you may play 1 [Kiriha Aonuma] from your hand without paying its play cost.",
                "【登場時】自分の「蒼沼キリハ」がいるとき、自分のトラッシュから、「メタルグレイモン」1枚を手札に戻せる。自分の「蒼沼キリハ」がいないとき、自分の手札から、「蒼沼キリハ」1枚をコストを支払わずに登場できる。",
                "【登場時】場上存在我方的「蒼沼桐葉」時，可從我方廢卡區中，將1張「機械暴龍獸」放回手牌。場上不存在我方的「蒼沼桐葉」時，從我方手牌中，1張「蒼沼桐葉」不需耗費消耗值即可登場。",
                "【登场时】当我方的场上存在“苍沼切羽”时，可以从我方的废弃区中，将1张“机械暴龙兽”放回到手牌中。当我方的场上不存在“苍沼切羽”时，可以从我方的手牌中，不支付费用登场1张“苍沼切羽”。",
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
                "[When Attacking][Once Per Turn] If this Digimon has [Blue Flare] in its traits and your opponent has 2 or more Digimon in play, 1 of your opponent's Digimon can't attack or block until the end of your opponent's turn.",
                "【アタック時】[ターンに1回]このデジモンが特徴に「ブルーフレア」を持ち、相手のデジモンが2体以上いるとき、次の相手のターン終了まで、相手のデジモン1体はアタックとブロックができない。",
                "【攻擊時】［每回合1次］此數碼寶貝擁有「Blue Flare」特徵，且場上存在對方的數碼寶貝2隻以上時，在下一個對方回合結束前，對方1隻數碼寶貝不能攻擊和格擋。",
                "【攻击时】[每回合1次]当此数码宝贝拥有“蓝色闪耀”特征，且对方的场上存在2只或更多数码宝贝时，直到下个对方的回合结束为止，对方的1只数码宝贝无法进行攻击和阻挡。",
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
                run: |ctx| inherited_when_attacking_restrict(ctx),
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
    static BF: CardDef = CardDef {
        number: "T-BF",
        name: "BlueFlare4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] without a Kiriha: play a [Kiriha Aonuma] Tamer from hand for free.
    // [On Play] fires on a play from hand (NOT on digivolution, §8-1).
    #[test]
    fn on_play_without_kiriha_plays_kiriha_free() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &KIRIHA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT10-021".into(), "T-KIR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-KIR")),
            "Kiriha played"
        );
    }

    // [On Play] with a Kiriha in play + a [MetalGreymon] in trash: return it.
    #[test]
    fn on_play_with_kiriha_returns_metalgreymon() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &KIRIHA, &MG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(2, &["T-KIR"]));
        g.players[0].hand = vec!["BT10-021".into()];
        g.players[0].trash = vec!["T-MG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
            "MetalGreymon returned"
        );
    }

    static TAMER: CardDef = CardDef {
        number: "T-TM21",
        name: "Tamermon21",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL21",
        name: "Deletermon21",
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
        g.players[0].battle.push(inst(1, &["BT10-021"]));
        g.players[0].battle.push(inst(2, &["T-TM21"]));
        g.players[0].battle.push(inst(3, &["T-DEL21"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
        assert!(tamer.stack().iter().any(|x| x == "BT10-021"));
    }

    // inherited [When Attacking]: [Blue Flare] carrier + opp 2 Digimon → restrict 1 opp.
    #[test]
    fn inherited_restricts_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BF, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT10-021", "T-BF"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let mods = crate::collect_modifiers(c, &reg, 10);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "restricted attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "restricted block"
        );
    }
}
