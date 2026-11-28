//! BT3-043 Kentaurosmon（スレイプモン） — Yellow Digimon, Lv.6, DP 11000, play cost 12, Mega,
//! [Holy Warrior/Royal Knight], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect: [When Digivolving] Up to 5 of your opponent's Digimon gain ＜Security Attack -2＞ (This
//!         Digimon checks 2 fewer security cards) until the end of your opponent's next turn.
//!         [On Deletion] 1 of your opponent's Digimon gets -11000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! - printed `[When Digivolving]` (`ActiveAt::Top`): "Up to 5" is a labeled mass pick (NOT a yes/no
//!   gate — decision UX: "up to N" is labeled-only): `pick_digimons_prompt(opponent, 0, 5)` → grant
//!   every chosen one ＜Security Attack -2＞ (`Op::GrantKeyword`, one op over all targets) for the A3
//!   "until the end of your opponent's next turn" window. Empty choice ⇒ no grant.
//! - printed `[On Deletion]` (`When::OnDeletion`, self-trigger): a labeled mandatory pick of 1
//!   opponent Digimon → `Op::ModifyDp{ -11000, ThisTurn }` (skip if the opponent has none).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_043::DP_DOWN_PICK;
use crate::decision::prompt::catalog::bt3_043::SEC_ATK_DOWN_PICK;

fn when_digivolving_mass_grant(ctx: &Ctx) -> RunResult {
    let targets = ctx.pick_digimons_prompt(Filter::opponent_digimon(), 0, 5, &SEC_ATK_DOWN_PICK)?;
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets,
        keyword: Kw::SecurityAttack(-2),
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

fn on_deletion_dp_down(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_DOWN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -11000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-043",
    name: "スレイプモン",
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
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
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
                "[On Deletion] 1 of your opponent's Digimon gets -11000 DP for the turn.",
                "【消滅時】このターンの間、相手のデジモン1体のDPを-11000する。",
                "【消滅時】此回合內，對方1隻數碼寶貝的DP值-11000。",
                "【消灭时】本回合中，对方1只数码宝贝的DP-11000。",
            ),
        },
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
                "[When Digivolving] Up to 5 of your opponent's Digimon gain ＜Security Attack -2＞ (This Digimon checks 2 fewer security cards) until the end of your opponent's next turn.",
                "【進化時】次の相手のターン終了時まで、相手のデジモン5体までに≪セキュリティアタック-2≫（このデジモンがチェックするセキュリティの枚数-2）を与える。",
                "【進化時】在下一個對方回合結束前，造成對方至多5隻數碼寶貝《安全區攻擊-2》（此數碼寶貝進行確認安全區的張數-2）。",
                "【进化时】直到下个对方的回合结束时为止，给与对方的最多5只数码宝贝《安防攻击-2》（此数码宝贝判定安防卡牌的张数-2）效果。",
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
                run: |ctx| when_digivolving_mass_grant(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_dp_down(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A big attacker to delete Kentaurosmon for the [On Deletion] test.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: pick 2 of the opponent's 3 Digimon → each gains ＜Security Attack -2＞.
    #[test]
    fn when_digivolving_grants_security_attack_to_chosen_opponents() {
        let reg = Registry::new(vec![&CARD, &Y5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-Y5"], false)); // digivolve source
        g.players[1].battle.push(stack_of(10, &["T-FOE"], false));
        g.players[1].battle.push(stack_of(11, &["T-FOE"], false));
        g.players[1].battle.push(stack_of(12, &["T-FOE"], false));
        g.players[0].hand = vec!["BT3-043".into()];
        g.players[0].deck = vec!["T-Y5".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        let c = e.committed();
        let has_minus2 = |iid: crate::Iid| {
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .is_some_and(|i| {
                    i.buffs()
                        .iter()
                        .any(|b| b.kind == BuffKind::Keyword(Kw::SecurityAttack(-2)))
                })
        };
        assert!(
            has_minus2(10) && has_minus2(11),
            "both chosen opponents gained ＜Security Attack -2＞"
        );
        assert!(!has_minus2(12), "the unchosen opponent did not");
    }

    // [On Deletion]: Kentaurosmon (11000) attacks a suspended 15000 ⇒ it is deleted; its
    // [On Deletion] drops a chosen opponent Digimon by -11000 for the turn.
    #[test]
    fn on_deletion_drops_opponent_dp_by_11000() {
        let reg = Registry::new(vec![&CARD, &BIG, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT3-043"], false)); // 11000 attacker (will die)
        g.players[1].battle.push(stack_of(2, &["T-BIG"], true)); // 15000 suspended (deletes it)
        g.players[1].battle.push(stack_of(3, &["T-FOE"], false)); // the -11000 target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        let c = e.committed();
        // 5000 - 11000 floors to 0 (§2-5: an effective DP read can't go below 0).
        assert_eq!(
            crate::effective_dp(c, &reg, 3),
            0,
            "the chosen foe was dropped by -11000"
        );
    }
}
