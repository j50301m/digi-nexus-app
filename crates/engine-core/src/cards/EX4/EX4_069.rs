//! EX4-069 Gaia Reactor（ガイアリアクター） — Option / Black / play cost 6.
//! [Effect]
//!   [Main] Choose 1 of each player's Digimon with the highest play cost. Delete all other Digimon.
//! [Security] [Security] Activate this card's [Main] effect.
//! Q&A: Q3512 — the player USING this card chooses the kept Digimon for BOTH players.
//!
//! - `[Main]`/`[Security]` (one body): for EACH player, among that player's highest EFFECTIVE
//!   play-cost Digimon, the CONTROLLER (Q3512) keeps 1 (forced when a single tie). Then delete every
//!   OTHER Digimon on both boards.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_069::KEEP_OPP;
use crate::decision::prompt::catalog::ex4_069::KEEP_YOURS;

/// Among `filter`'s Digimon, keep 1 of those tied at the highest effective play cost (forced when a
/// single tie). `None` when there are no such Digimon.
fn keep_highest(
    ctx: &Ctx,
    filter: Filter,
    prompt: &PromptRef,
) -> Result<Option<Iid>, NeedDecision> {
    let ids = ctx.all_digimons(filter);
    // Ruling 56 / Q5796: a Digimon with NO play cost is not in the comparison — with only
    // cost-less candidates there is no highest play cost card at all.
    let max = CardNumber::highest(
        ids.iter()
            .map(|i| ctx.game.effective_play_cost(ctx.registry, i)),
    );
    if !max.exists() {
        return Ok(None);
    }
    let tied: Vec<Iid> = ids
        .into_iter()
        .filter(|i| ctx.game.effective_play_cost(ctx.registry, i) == max)
        .collect();
    match tied.as_slice() {
        [only] => Ok(Some(only.clone())),
        _ => Ok(ctx
            .pick_from_iids_prompt(tied, 1, 1, prompt)?
            .into_iter()
            .next()),
    }
}

fn gaia_reactor(ctx: &Ctx) -> RunResult {
    let mut keep: Vec<Iid> = Vec::new();
    if let Some(iid) = keep_highest(ctx, Filter::your_digimon(), &KEEP_YOURS)? {
        keep.push(iid);
    }
    if let Some(iid) = keep_highest(ctx, Filter::opponent_digimon(), &KEEP_OPP)? {
        keep.push(iid);
    }
    // "Delete all other Digimon" (both players').
    let ops: Vec<Op> = Simultaneous::Delete {
        targets: ctx
            .all_digimons(Filter::any_digimon())
            .into_iter()
            .filter(|iid| !keep.contains(iid))
            .collect(),
    }
    .into_ops();
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-069",
    name: "ガイアリアクター",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(6),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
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
                "[Main] Choose 1 of each player's Digimon with the highest play cost. Delete all other Digimon.",
                "【メイン】最も登場コストの高いお互いのデジモン1体ずつを選ぶ。選ばなかったデジモン全てを消滅させる。",
                "【主要】選擇雙方各1隻登場消耗值最高的數碼寶貝。消滅全數未選擇的數碼寶貝。",
                "【主要】选择双方各1只登场费用最高的数码宝贝。消灭所有没有被选择的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| gaia_reactor(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| gaia_reactor(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BSRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "BlackSource",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: each player keeps their single highest-cost Digimon; all others are deleted.
    // [Security] (effect index 1): the checked Option runs the same [Main] body — each side keeps
    // only its highest-DP Digimon and everything else dies.
    #[test]
    fn security_runs_the_main_body() {
        let reg = Registry::new(vec![&CARD, &BSRC, &BIG, &SMALL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, "T-BIG")); // your highest — kept
        g.players[0].battle.push(inst(2, "T-SMALL")); // yours, lower — deleted
        g.players[1].battle.push(inst(9, "T-BIG")); // their highest (the attacker) — kept
        g.players[1].battle.push(inst(10, "T-SMALL")); // theirs, lower — deleted
        g.players[1].deck = vec!["T-SMALL".into(); 3];
        g.players[0].security = vec![SecCard::down("EX4-069".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1)
                && c.players[1].battle.iter().any(|i| i.iid == 9),
            "each side kept its highest-DP Digimon"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2)
                && !c.players[1].battle.iter().any(|i| i.iid == 10),
            "every other Digimon was deleted"
        );
    }

    #[test]
    fn keeps_one_highest_per_player_deletes_rest() {
        let reg = Registry::new(vec![&CARD, &BSRC, &BIG, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-069".into()];
        g.players[0].battle.push(inst(1, "T-BSRC")); // cost 4 — kept (highest of p0)
        g.players[0].battle.push(inst(2, "T-SMALL")); // cost 3 — deleted
        g.players[1].battle.push(inst(10, "T-BIG")); // cost 12 — kept (highest of p1)
        g.players[1].battle.push(inst(11, "T-SMALL")); // cost 3 — deleted
        let mut e = Engine::new(g, &reg);
        // Both players have a single highest-cost Digimon → auto-kept, no picks.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "p0's cost-4 kept"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "p0's cost-3 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "p1's cost-12 kept"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "p1's cost-3 deleted"
        );
    }

    // Tie among the controller's highest cost → the controller (Q3512) chooses which to keep.
    #[test]
    fn controller_chooses_kept_on_tie() {
        let reg = Registry::new(vec![&CARD, &BSRC, &BIG, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-069".into()];
        g.players[0].battle.push(inst(1, "T-BIG")); // cost 12 (tie)
        g.players[0].battle.push(inst(2, "T-BIG")); // cost 12 (tie)
        // §4-22: using the Black Gaia Reactor needs a Black field source. This cost-4 black Digimon
        // satisfies the colour requirement and, being below the cost-12 tie, is deleted as an "other".
        g.players[0].battle.push(inst(3, "T-BSRC"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1])); // keep iid 1
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the chosen tie was kept"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other tie was deleted"
        );
    }
}
