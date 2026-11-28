//! BT22-051 Okuwamon（オオクワモン） — Digimon / Green / Lv.5 / DP 7000 / play 8 / Ultimate / Virus / [Insectoid][CS].
//! Digivolve: Green Lv.4: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait:
//!   Cost 3.
//! [Effect]
//!   ＜Fortitude＞
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, if this Digimon's stack
//!     has 2 or more same-level cards, return 1 of your opponent's suspended Digimon with the lowest DP
//!     to the hand.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash
//!     their top security card.
//! [Security] (none)
//!
//! References: Q4903, Q4904.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_051::RETURN_PICK;
use crate::decision::prompt::catalog::bt22_051::SUSPEND_PICK;

/// Q4903: whether `iid`'s stack has 2+ cards of the SAME level (among ALL stacked cards).
fn stack_has_two_same_level<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    iid: Iid,
) -> bool {
    let registry = registry.read_registry();

    stack_has_same_level_pair(game, registry, iid)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) "Suspend 1 of your opponent's Digimon."
    let suspended = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?;
    if let Some(iid) = suspended {
        ops.push(Op::Suspend { iid });
    }
    if ops.is_empty() {
        return_lowest_suspended(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            return_lowest_suspended(ctx)
        }))
    }
}

fn return_lowest_suspended(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // (2) "Then, if this Digimon's stack has 2+ same-level cards, return 1 of your opponent's
    //     suspended Digimon with the lowest DP to the hand."
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Sequence(ops));
    };
    if stack_has_two_same_level(ctx.game, ctx.registry, me) {
        let cands: Vec<Iid> = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|i| ctx.game.instance(i).is_some_and(|inst| inst.suspended()))
            .collect();
        let min_dp = CardNumber::lowest(cands.iter().map(|i| ctx.dp(i)));
        if min_dp.exists() {
            let ties: Vec<Iid> = cands.into_iter().filter(|i| ctx.dp(i) == min_dp).collect();
            let chosen = if ties.len() == 1 {
                ties.first().cloned()
            } else {
                ctx.pick_from_iids_prompt(ties, 1, 1, &RETURN_PICK)?
                    .first()
                    .cloned()
            };
            if let Some(t) = chosen {
                ops.push(Op::ReturnToHand { iid: t });
            }
        }
    }
    Ok(Outcome::Sequence(ops))
}

/// inherited `[All Turns][OPT]` `When::WhenWinningBattle`: trash the opponent's top security card.
fn inherited_win_trash_security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-051",
    name: "オオクワモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::CS],
    properties: &[Property::Fortitude],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, if this Digimon's stack has 2 or more same-level cards, return 1 of your opponent's suspended Digimon with the lowest DP to the hand.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。その後、このデジモンにLv.の同じカードが2枚以上重ねられているなら、最もDPの低いレスト状態の相手のデジモン1体を手札に戻す。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。之後，若疊放在此數碼寶貝、相同Lv.的卡片有2張以上，將對方1隻DP值最低休息狀態的數碼寶貝放回手牌。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。此后， 若此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则将对方1只DP最低且处于休息状态的数码宝贝放回到其手牌中。",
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
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_win_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE_HI: CardDef = CardDef {
        number: "T-FHI",
        name: "FoeHimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE_LO: CardDef = CardDef {
        number: "T-FLO",
        name: "FoeLomon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Okuwamon (Lv.5) digivolves FROM Lv.4; two Lv.4 cards in the stack make "2 same-level cards".
    static GRN4: CardDef = CardDef {
        number: "T-GRN4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] (effect index 0): playing Okuwamon (a bare stack — no same-level pair) suspends 1
    // opponent Digimon; the lowest-DP-bounce clause is skipped.
    #[test]
    fn on_play_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE_HI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-051".into()];
        g.players[1].battle.push(inst(10, &["T-FHI"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
    }

    // [When Digivolving] with a same-level stack (Lv.5 Okuwamon over a Lv.5 under-card): suspend the
    // higher-DP foe, then bounce the LOWEST-DP suspended foe (the pre-suspended low one).
    #[test]
    fn on_play_suspends_then_bounces_lowest_dp_suspended() {
        let reg = Registry::new(vec![&CARD, &FOE_HI, &FOE_LO, &GRN4]);
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 5;
        g2.memory = 9;
        g2.next_iid = 40;
        // Two Lv.4 green cards → Okuwamon (Lv.5) digivolves on top → stack levels [4,4,5] = 2 same-level.
        g2.players[0].battle.push(inst(1, &["T-GRN4", "T-GRN4"]));
        g2.players[0].hand = vec!["BT22-051".into()];
        g2.players[0].deck = vec!["T-FLO".into()]; // §8-1-3 draw
        g2.players[1].battle.push(inst(10, &["T-FHI"]));
        let mut lo2 = inst(11, &["T-FLO"]);
        lo2.suspended = true;
        g2.players[1].battle.push(lo2);
        let mut e = Engine::new(g2, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&10) && options.len() > 1 =>
                {
                    e.answer_choice(Answer::Iids(vec![10])) // suspend the high one
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the high-DP foe was suspended"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the lowest-DP suspended foe was returned to the hand"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FLO".to_string()),
            "it went to the opponent's hand"
        );
    }

    // Inherited [All Turns]: Okuwamon (buried) wins a battle → trash the opponent's top security card.
    #[test]
    fn inherited_battle_win_trashes_opponent_security() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        // A Lv.6-ish top over Okuwamon (the inherited box is live); high DP so it wins the battle.
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE_LO, &GRN4, &TOP]);
        g.players[0].battle.push(inst(1, &["BT22-051", "T-TOP"])); // Okuwamon buried under Topmon
        let mut foe = inst(10, &["T-FLO"]); // 2000, suspended → attackable
        foe.suspended = true;
        g.players[1].battle.push(foe);
        g.players[1].security = vec!["T-FLO".into(), "T-FLO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe lost the battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security card was trashed"
        );
    }
    #[test]
    fn failed_suspend_does_not_predict_a_new_lowest_target() {
        let reg = Registry::new(vec![&CARD, &FOE_HI, &FOE_LO, &GRN4]);
        for blocked in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 9;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["T-GRN4", "T-GRN4"]));
            g.players[0].hand = vec!["BT22-051".into()];
            g.players[0].deck = vec!["T-FLO".into()];
            g.players[1]
                .battle
                .push(inst(10, &["T-FHI"]).with_suspended(true));
            let mut low = inst(11, &["T-FLO"]);
            if blocked {
                low.buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Suspend),
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[1].battle.push(low);
            let mut e = Engine::new(g, &reg);
            act_scripted(
                &mut e,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                &[Answer::Iids(vec![11])],
            );
            let c = e.committed();
            assert_eq!(
                c.players[1].hand,
                vec![if blocked { "T-FHI" } else { "T-FLO" }.to_string()]
            );
            assert_eq!(c.players[1].battle[0].iid, if blocked { 11 } else { 10 });
            assert_eq!(c.players[1].battle[0].suspended, !blocked);
        }
    }
}
