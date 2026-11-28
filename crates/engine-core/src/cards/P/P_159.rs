//! P-159 Rook Device / ルーク・デヴァイス — option; colors: black.
//! Lv: None; DP: None; play/use: 3; form: None; attribute: None.
//! Traits: デヴァイス.
//! [効果] 自分の「ルーク・デヴァイス」がバトルエリアにない間、このカードは色条件を無視できる。
//! [効果] このカードがバトルエリアから効果で破棄されたとき、相手のターン終了まで、自分のデジモン1体は≪再起動≫と≪ブロッカー≫を得て、DP+2000。
//! [効果] 【メイン】相手のターン終了まで、自分のデジモン1体は≪再起動≫と≪ブロッカー≫を得て、DP+2000。その後、このカードをバトルエリアに置く。
//! [セキュリティ効果] 【セキュリティ】相手のデジモン1体を≪退化2≫。その後、このカードを手札に加える。

use crate::card_query::catalog::p_159 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_159::*;

fn waiver(pctx: &PersistentCtx) -> bool {
    !controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.matches_name(&query::ROOK)
    })
}
fn buff(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &TARGET_PROMPT)? else {
        return Ok(vec![]);
    };
    let duration = until_their_turn_end(ctx);
    Ok(vec![
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::Reboot,
            duration: duration.clone(),
        },
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::Blocker,
            duration: duration.clone(),
        },
        Op::ModifyDp {
            iid,
            delta: 2000,
            duration,
        },
    ])
}
fn main(ctx: &Ctx) -> RunResult {
    let mut ops = buff(ctx)?;
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}
fn trashed(ctx: &Ctx) -> RunResult {
    if !matches!(&ctx.event,Event::OptionTrashedFromBattle {members} if members.iter().any(|m|m.owner==ctx.controller))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(ops_or_nothing(buff(ctx)?))
}
fn security(ctx: &Ctx) -> RunResult {
    let mut ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &DEGENERATE_PROMPT)?
        .into_iter()
        .map(|iid| Op::DeDigivolve { iid, max: 2 })
        .collect::<Vec<_>>();
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "P-159",
    name: "ルーク・デヴァイス",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::DEVICE],
    effect_texts: &[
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
                "[Main] Until the end of your opponent's turn, 1 of your Digimon gains ＜Reboot＞ and ＜Blocker＞, and gets +2000 DP. Then, place this card in the battle area.",
                "【メイン】相手のターン終了まで、自分のデジモン1体は≪再起動≫と≪ブロッカー≫を得て、DP+2000。その後、このカードをバトルエリアに置く。",
                "【主要】在對方回合結束前，我方1隻數碼寶貝獲得《再起動》和《格擋》，DP值+2000。之後，將這張卡片放置在戰鬥區。",
                "【主要】直到对方的回合结束为止，我方的1只数码宝贝获得《重启》和《阻挡者》效果，DP+2000。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-trashed",
            registrations: &[1],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from the battle area, until the end of your opponent's turn, 1 of your Digimon gains ＜Reboot＞ and ＜Blocker＞, and gets +2000 DP.",
                "このカードがバトルエリアから効果で破棄されたとき、相手のターン終了まで、自分のデジモン1体は≪再起動≫と≪ブロッカー≫を得て、DP+2000。",
                "這張卡片因效果而從戰鬥區中被廢除時，在對方回合結束前，我方1隻數碼寶貝獲得《再起動》和《格擋》，DP值+2000。",
                "当此卡牌因效果从战斗区中被丢弃时，直到对方的回合结束为止，我方的1只数码宝贝获得《重启》和《阻挡者》效果，DP+2000。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, add this card to the hand.",
                "【セキュリティ】相手のデジモン1体を≪退化2≫。その後、このカードを手札に加える。",
                "【安全區】將對方1隻數碼寶貝《退化2》。之後，將這張卡片加入手牌。",
                "【安防】将对方的1只数码宝贝《退化2》。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        }),
        Effect::new(
            When::OptionTrashedFromBattle,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trashed(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    color_waiver: Some(waiver),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input, instance};
    fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    fn board() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 20];
            player.security = vec![SecCard::down("ST1-03".into()); 6];
        }
        game
    }
    fn scripted<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        action: Action,
        answers: &[Answer],
    ) {
        let mut step = input(engine, registry, Ok(action));
        let mut cursor = 0;
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine
                .decision()
                .expect("real public pause")
                .kind
                .selection_kind()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                _ => {
                    let result = answers
                        .get(cursor)
                        .unwrap_or_else(|| {
                            panic!("missing scenario answer at {:?}", engine.decision())
                        })
                        .clone();
                    cursor += 1;
                    result
                }
            };
            step = answer(engine, registry, raw);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            cursor,
            answers.len(),
            "every declared answer reached a public pause"
        );
    }
    #[test]
    fn main_grants_all_three_benefits_then_places_and_expiry_uses_the_opponents_turn_end() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle.push(instance(1, &["ST1-03"], false));
        game.players[0].hand = vec!["P-159".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1])],
        );
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 4000);
        assert!(crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::Reboot
        ));
        assert!(crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::Blocker
        ));
        assert!(
            engine.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("P-159"))
        );
        scripted(&mut engine, &registry, Action::Pass, &[]);
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 4000);
        scripted(&mut engine, &registry, Action::Pass, &[]);
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 2000);
        assert!(!crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::Blocker
        ));
        assert!(!crate::has_keyword(
            engine.committed(),
            &registry,
            1,
            Property::Reboot
        ));
    }
    #[test]
    fn pawn_payment_trashes_this_option_and_the_trash_side_reactor_still_buffs_a_surviving_digimon()
    {
        let registry = registry();
        let mut game = board();
        game.memory = 5;
        let mut pawn = instance(1, &["P-155"], false).with_effect_placement();
        pawn.entered_turn = 1;
        game.players[0].battle = vec![
            pawn,
            instance(2, &["P-159"], false).with_effect_placement(),
            instance(3, &["ST1-03"], false),
        ];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::ActivateMain { iid: 1 },
            &[
                Answer::Bool(true),
                Answer::Iids(vec![2]),
                Answer::Iids(vec![3]),
            ],
        );
        assert_eq!(engine.committed().players[0].battle.len(), 1);
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 3), 4000);
        assert_eq!(engine.committed().memory, 6);
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "P-159")
        );
    }
    #[test]
    fn security_de_digivolves_two_actual_tops_then_returns_the_option() {
        let registry = registry();
        let mut game = board();
        game.turn = 1;
        game.memory = -10;
        game.players[0].security.push(SecCard::down("P-159".into()));
        game.players[1].battle.push(instance(
            10,
            &["ST1-03", "ST1-05", "ST1-09", "ST1-11"],
            false,
        ));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10]), Answer::Number(2)],
        );
        assert_eq!(
            engine.committed().players[1].battle[0].stack(),
            vec!["ST1-03", "ST1-05"]
        );
        assert!(
            engine.committed().players[1]
                .trash
                .iter()
                .any(|card| card.number() == "ST1-09")
        );
        assert!(
            engine.committed().players[1]
                .trash
                .iter()
                .any(|card| card.number() == "ST1-11")
        );
        assert!(
            engine.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == "P-159")
        );
    }
    #[test]
    fn no_digimon_target_still_places_rook_and_its_named_presence_removes_the_color_waiver() {
        let registry = registry();
        let mut game = board();
        game.players[0].hand = vec!["P-159".into(), "P-159".into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("P-159")
        );
        assert!(
            !crate::legal_actions(engine.committed(), &registry)
                .unwrap()
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                })
        );
    }
}
