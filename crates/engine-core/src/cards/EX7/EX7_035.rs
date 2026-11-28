//! EX7-035 Triceramon（トリケラモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Data,
//!   [Ceratopsian]/[NSp].
//! Digivolve: Green Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[NSp] trait: Cost 3
//! [Effect]
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. That Digimon can't unsuspend
//!     until the end of their turn.
//!   (Rule) Trait: Has [Dinosaur] Type.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash
//!     their top security card.
//! [Security] (none)
//!
//! References: Q3849, §1-3-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_035::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: suspend 1 opponent Digimon, and it can't unsuspend until the end
/// of their turn (Q3849: the lock is given regardless of whether the suspend was a transition).
fn suspend_and_lock(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::Suspend {
            iid: target.clone(),
        },
        Op::Restrict {
            iid: target,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

/// inherited `[All Turns][Once Per Turn]` `When::WhenWinningBattle`: this Digimon deleted an
/// opponent's Digimon in battle → trash the opponent's top security card. NO turn gate ([All Turns]).
fn inherited_trash_security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-035",
    name: "トリケラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[NSp] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CERATOPSIAN, crate::TypeTrait::NSP],
    rule_traits: &["恐竜型"],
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. That Digimon can't unsuspend until the end of their turn.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。相手のターン終了まで、そのデジモンはアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。在對方回合結束前，該數碼寶貝無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。直到对方的回合结束为止，该数码宝贝无法转换为活跃状态。",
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
                run: |ctx| suspend_and_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_and_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The GREEN Lv.4 base the printed digivolve line requires.
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The carrier Triceramon is buried under, for the inherited [All Turns] battle-win box.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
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
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    // [On Play]: suspend the opponent Digimon AND restrict it from unsuspending.
    #[test]
    fn on_play_suspends_and_locks_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = base_game();
        g.memory = 10; // above the play cost of 7
        g.players[0].hand = vec!["EX7-035".into()];
        g.players[1].battle.push(inst(2, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("still on the field");
        assert!(foe.suspended, "the opponent Digimon was suspended");
        assert!(
            crate::state::restriction_active(c, &reg, 2, Restriction::Unsuspend),
            "the same target is locked from unsuspending"
        );
    }

    // Q3849 regression: an ALREADY-suspended opponent Digimon still gets the unsuspend lock (both ops
    // still target it — reverting to "only lock if the suspend transitioned" would break this).
    #[test]
    fn when_digivolving_q3849_already_suspended_target_still_locked() {
        let reg = Registry::new(vec![&CARD, &FOE, &GREEN4]);
        let mut g = base_game();
        g.memory = 10; // above the digivolve cost of 3
        g.players[0].battle.push(inst(1, &["T-G4"], false));
        g.players[0].hand = vec!["EX7-035".into()];
        g.players[0].deck = vec!["T-G4".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(2, &["T-FOE"], true)); // ALREADY suspended
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            crate::state::restriction_active(c, &reg, 2, Restriction::Unsuspend),
            "Q3849: the lock still lands on the already-suspended target"
        );
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("still on the field");
        assert!(foe.suspended, "remains suspended");
    }

    // inherited [All Turns] (buried under a host): winning a battle by deleting the opponent's
    // Digimon → trash the opponent's top security (no turn gate).
    #[test]
    fn inherited_win_trashes_opponent_top_security_when_buried() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE]);
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["EX7-035", "T-HOST"], false)); // Triceramon buried under Hostmon
        g.players[1].battle.push(inst(2, &["T-FOE"], true)); // suspended — attackable
        g.players[1].security = vec![SecCard::down("T-FOE".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the defender was deleted (9000 DP host vs 4000 DP defender)"
        );
        assert!(
            c.players[1].security.is_empty(),
            "their top security card was trashed"
        );
    }
}
