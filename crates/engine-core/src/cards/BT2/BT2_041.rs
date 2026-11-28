//! BT2-041 ShineGreymon（シャイングレイモン） — Yellow Digimon, Lv.6, DP 11000, play cost 12, Mega, [Light Dragon],
//! Vaccine.
//! Digivolve: Yellow Lv.5: Cost 4.
//! Effect: [When Digivolving] Suspend all of your yellow Tamers. For each Tamer you suspend this
//!         way, activate the following effect:・1 of your opponent's Digimon gets -4000 DP for the
//!         turn.
//!         [Your Turn] This Digimon gets +1000 DP for each Tamer you have in play.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_041::DEBUFF_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Suspend the current yellow Tamers; only actual successful suspends earn applications.
    let to_suspend: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_tamer() && d.has_color(Color::Yellow))
        })
        .map(|inst| inst.iid())
        .collect();
    if to_suspend.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        Simultaneous::Suspend {
            targets: to_suspend,
        }
        .into_ops(),
        move |ctx, applied| {
            let actual = applied.count(0);
            debuff_each(ctx, actual)
        },
    ))
}

fn debuff_each(ctx: &Ctx, remaining: usize) -> RunResult {
    if remaining == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    // Q1014/1015: each application selects independently, without draining pending effects.
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid,
            delta: -4000,
            duration: Duration::ThisTurn,
        }],
        move |ctx, _| debuff_each(ctx, remaining - 1),
    ))
}
pub static CARD: CardDef = CardDef {
    number: "BT2-041",
    name: "シャイングレイモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    }],
    traits: &[crate::TypeTrait::LIGHT_DRAGON],
    effect_texts: &[EffectText {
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
            "[When Digivolving] Suspend all of your yellow Tamers. For each Tamer you suspend this way, activate the following effect:・1 of your opponent's Digimon gets -4000 DP for the turn.",
            "【進化時】黄の自分のテイマー全てをレストさせる。この効果でレストさせた黄のテイマー1体ごとに、以下の効果を発揮する。・このターンの間、相手のデジモン1体のDPを-4000する。",
            "【進化時】使我方黃色馴獸師全體休息。以此效果休息的每1隻黃色馴獸師，可發揮以下效果。・在此回合，對方1隻數碼寶貝的DP值-4000。",
            "【进化时】将我方场上所有的黄色驯兽师转换为休息状态，通过此效果转换为休息状态的黄色驯兽师每有1张，发动1次以下效果。\n·本回合中，对方1只数码宝贝的DP-4000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_battle(Side::Yours, |inst| {
                    top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
                })
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Yellowfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static YTAMER: CardDef = CardDef {
        number: "T-YTMR",
        name: "Yellow Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RTAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Red Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: 2 unsuspended yellow Tamers + 1 already-suspended yellow Tamer ⇒ suspend
    // the 2, fire -4000 twice. Persistent: 3 Tamers in play ⇒ +3000 to ShineGreymon.
    #[test]
    fn suspends_yellow_tamers_and_debuffs_per_suspend() {
        let reg = Registry::new(vec![&CARD, &SRC5, &YTAMER, &RTAMER, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.players[0].battle.push(stack_of(1, &["T-SRC5"], false)); // the digivolve source
        g.players[0].battle.push(stack_of(2, &["T-YTMR"], false)); // unsuspended yellow Tamer
        g.players[0].battle.push(stack_of(3, &["T-YTMR"], false)); // unsuspended yellow Tamer
        g.players[0].battle.push(stack_of(4, &["T-YTMR"], true)); // ALREADY suspended ⇒ no -4000
        g.players[0].hand = vec!["BT2-041".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(stack_of(10, &["T-OPP"], false)); // a target (8000)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .filter(|i| [2, 3].contains(&i.iid))
                .all(|i| i.suspended),
            "all actual suspends precede the first DP question"
        );
        // Two -4000 picks (both onto iid 10): 8000 − 4000 − 4000 = 0 ⇒ §17 deletes it.
        let mut r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(
            crate::effective_dp(e.game(), &reg, 10),
            4000,
            "first application precedes the second target question without draining pending effects"
        );
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "8000 − 8000 = 0 DP ⇒ deleted by the two -4000s"
        );
    }

    // Regression: "all of your yellow Tamers" is judged by CURRENT colour — a
    // printed-red Tamer an effect made yellow (§2-2 gained colour, Q1728) IS suspended and earns
    // its -4000. (The printed read skipped it: no suspend, no debuff.)
    #[test]
    fn suspends_a_tamer_that_is_yellow_only_by_effect_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &SRC5, &YTAMER, &RTAMER, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-SRC5"], false));
        let mut tamer = stack_of(2, &["T-RTMR"], false); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT2-041".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("tamer")
                .suspended,
            "the Tamer is yellow NOW, so it was suspended"
        );
        assert_eq!(crate::effective_dp(c, &reg, 10), 4000, "8000 − 4000");
    }

    // [Your Turn] +1000 per Tamer (any colour): ShineGreymon (11000) with a yellow + a red Tamer
    // reads 13000.
    #[test]
    fn plus_1000_per_tamer_in_play() {
        let reg = Registry::new(vec![&CARD, &YTAMER, &RTAMER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(stack_of(1, &["BT2-041"], false));
        g.players[0].battle.push(stack_of(2, &["T-YTMR"], false));
        g.players[0].battle.push(stack_of(3, &["T-RTMR"], false));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000, "11000 + 2×1000");
        // On the opponent's turn the [Your Turn] persistent is inactive.
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000);
    }

    #[test]
    fn blocked_suspends_do_not_create_extra_debuffs() {
        let reg = Registry::new(vec![&CARD, &SRC5, &YTAMER, &OPP, &FILL]);
        for locked in 0..=2 {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 2;
            game.memory = 4;
            game.players[0].battle.push(stack_of(1, &["T-SRC5"], false));
            for offset in 0..2 {
                let mut tamer = stack_of(2 + offset, &["T-YTMR"], false);
                if offset < locked {
                    tamer.buffs_mut().push(Buff::rule(
                        BuffKind::Restrict(Restriction::Suspend),
                        crate::DurationData::Permanent,
                    ));
                }
                game.players[0].battle.push(tamer);
            }
            game.players[0].hand.push("BT2-041".into());
            game.players[0].deck.push("T-FILL".into());
            game.players[1].battle.push(stack_of(10, &["T-OPP"], false));
            let mut engine = Engine::new(game, &reg);
            let mut result = engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut questions = 0;
            while result == StepResult::AwaitDecision {
                assert!(questions < 2);
                questions += 1;
                result = engine.answer_choice(Answer::Iids(vec![10]));
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(questions, 2 - locked);
            if locked > 0 {
                assert_eq!(
                    crate::effective_dp(engine.committed(), &reg, 10),
                    4000 * locked as i32
                );
            }
        }
    }
}
