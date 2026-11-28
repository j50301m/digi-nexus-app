//! BT11-017 Marsmon（マルスモン） — Red Digimon, Lv.6, DP 12000, play cost 12, Mega, [Shaman]/[Olympos XII],
//!         Vaccine.
//! Digivolve: Red Lv.5: Cost 4.
//! Effect: ＜Raid＞ (When this Digimon attacks, you may switch the target of attack to 1 of your
//!           opponent's unsuspended Digimon with the highest DP.)
//!         [When Digivolving] ＜Blitz＞ (If your opponent has 1 or more memory, this Digimon may
//!           attack.)
//!         [Your Turn][Once Per Turn] When one of your Digimon's attack targets is switched,
//!           unsuspend this Digimon, and gain 1 memory for each red Tamer you have in play.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving_blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

fn your_digimon(ctx: &Ctx, iid: Iid) -> bool {
    crate::find_instance(ctx.game, iid).is_some_and(|(p, _)| p == ctx.controller)
}

fn red_tamer_count(ctx: &Ctx) -> u8 {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Red))
        })
        .count()
        .min(u8::MAX as usize) as u8
}

fn your_target_switched(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::TargetSwitched { attacker } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "one of YOUR Digimon's attack targets is switched" — broadcast: the attacker is friendly.
    if !your_digimon(ctx, attacker) {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: me }],
        |ctx, _| {
            let tamers = red_tamer_count(ctx);
            Ok(if tamers == 0 {
                Outcome::Nothing
            } else {
                Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: tamers as i32,
                }])
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT11-017",
    name: "マルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::OLYMPOS_XII],
    properties: &[Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Blitz＞ (If your opponent has 1 or more memory, this Digimon may attack.)",
                "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
                "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
                "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Digimon's attack targets is switched, unsuspend this Digimon, and gain 1 memory for each red Tamer you have in play.",
                "【自分のターン】[ターンに1回]自分のデジモンのアタックの対象が変更されたとき、このデジモンをアクティブにし、赤の自分のテイマー1体ごとにメモリー+1。",
                "【我方回合】［每回合1次］我方數碼寶貝的攻擊對象變更時，此數碼寶貝置為活動狀態，且我方每有1隻紅色馴獸師記憶體+1。",
                "【我方的回合】[每回合1次]当我方数码宝贝的攻击对象被变更时，将此数码宝贝转换为活跃状态，且我方的场上每存在1张红色驯兽师，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_blitz(ctx),
            },
        ),
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| your_target_switched(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    // A second (different) friendly attacker, suspended after attacking; a <Blocker> to switch.
    static FRIEND_ATK: CardDef = CardDef {
        number: "T-FA",
        name: "FriendAtk",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // No memory on the opponent’s side: no Blitz attack or lasting keyword.
    #[test]
    fn digivolving_with_positive_memory_does_not_offer_a_blitz_attack() {
        let reg = Registry::new(vec![&CARD, &RED5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R5"], false));
        g.players[0].hand = vec!["BT11-017".into()];
        g.players[0].deck = vec!["T-R5".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blitz),
            "the printed processing effect is held regardless of memory"
        );
    }

    // [Your Turn]: when ANOTHER friendly Digimon's attack target is switched (by a block), Marsmon
    // (suspended) unsuspends and gains 1 memory per red Tamer.
    #[test]
    fn ally_target_switch_unsuspends_self_and_gains_memory_per_red_tamer() {
        let reg = Registry::new(vec![&CARD, &RED5, &RED_TAMER, &FRIEND_ATK, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        // Marsmon on the field, SUSPENDED (it already attacked) — so the unsuspend is observable.
        g.players[0].battle.push(inst(1, &["BT11-017"], true));
        // A different friendly attacker that will be blocked → its target switches.
        g.players[0].battle.push(inst(2, &["T-FA"], false));
        // Two red Tamers → +2 memory.
        g.players[0].battle.push(inst(3, &["T-RT"], false));
        g.players[0].battle.push(inst(4, &["T-RT"], false));
        g.players[1].battle.push(inst(10, &["T-BLK"], false)); // <Blocker>
        let mut e = Engine::new(g, &reg);
        let before_mem = e.committed().memory;
        // The OTHER friendly Digimon attacks the player; the opponent blocks → target switches.
        let _ = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // declare the block → switch
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Marsmon unsuspended on the ally's target switch"
        );
        assert_eq!(
            c.memory - before_mem,
            2,
            "gained 1 memory per red Tamer (2 red Tamers)"
        );
    }

    // Regression: "each red Tamer you have in play" counts CURRENT colour — a
    // printed-blue Tamer an effect made red (§2-2 gained colour, Q1728) is the second red Tamer,
    // so the gain is 2. (The printed read counted 1.)
    #[test]
    fn a_tamer_that_is_red_only_by_effect_counts_toward_the_memory_gain() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "BlueTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &RED5,
            &RED_TAMER,
            &BLUE_TAMER,
            &FRIEND_ATK,
            &BLOCKER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-017"], true));
        g.players[0].battle.push(inst(2, &["T-FA"], false));
        g.players[0].battle.push(inst(3, &["T-RT"], false));
        let mut tamer = inst(4, &["T-BT"], false); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(inst(10, &["T-BLK"], false));
        let mut e = Engine::new(g, &reg);
        let before_mem = e.committed().memory;
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])], // declare the block → switch
        );
        assert_eq!(
            e.committed().memory - before_mem,
            2,
            "the blue-printed Tamer is red NOW ⇒ 2 red Tamers ⇒ +2"
        );
    }

    #[test]
    fn blitz_is_an_immediate_optional_attack_after_paying_four() {
        for accept in [false, true] {
            let reg = Registry::new(vec![&CARD, &RED5]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 3;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["T-R5"], false));
            g.players[0].hand = vec!["BT11-017".into()];
            g.players[0].deck = vec!["T-R5".into(); 2];
            g.players[1].deck = vec!["T-R5".into(); 2];
            g.players[1].security = vec!["T-R5".into(); 2];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            let DecisionKind::ChooseMode { labels, .. } =
                e.decision().unwrap().kind.selection_kind().clone()
            else {
                panic!("Blitz target question");
            };
            assert_eq!(
                labels
                    .iter()
                    .map(|label| label.en.as_ref())
                    .collect::<Vec<_>>(),
                vec!["decline", "player"]
            );
            assert_eq!(e.game().memory, -1);
            assert_eq!(
                e.answer_choice(Answer::Number(i32::from(accept))),
                StepResult::Idle
            );
            assert_eq!(
                e.committed().players[1].security.len(),
                if accept { 1 } else { 2 }
            );
            assert_eq!(
                e.events()
                    .iter()
                    .filter(|ev| matches!(ev, ClientEvent::AttackDeclared { .. }))
                    .count(),
                usize::from(accept)
            );
            assert!(crate::has_keyword(e.committed(), &reg, 1, Property::Blitz));
        }
    }
}
