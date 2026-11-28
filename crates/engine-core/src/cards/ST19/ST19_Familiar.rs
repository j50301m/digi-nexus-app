//! [Familiar]（使い魔） Token — Yellow Digimon Token, no level, DP 3000, [Puppet]-deck token created by
//! ST19-12 Cendrillmon ("[When Digivolving] You may play 2 [Familiar] Tokens").
//! Effect: [On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.
//!
//! W2 §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the
//! field, and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken`
//! (registry key "ST19-Familiar"); it is NOT a deck-legal card. Tokens have no printed level.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st19_familiar::DEBUFF;

// [On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.
fn on_deletion(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)? else {
        return Ok(Outcome::Nothing); // no opponent Digimon to weaken
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST19-Familiar",
    name: "使い魔",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    dp: CardNumber::new(3000),
    token: true,
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.",
            "【消滅時】ターン終了まで、相手のデジモン1体をDP-3000。",
            "【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-3000。",
            "【消灭时】直到回合结束为止，对方1只数码宝贝的DP-3000。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The token's [On Deletion] weakens an opponent Digimon by -3000 for the turn, and the token
    // leaves the GAME (§4-21) rather than the trash. Drive a real §17-1-3-1 deletion: a -3000 DP
    // buff drops the 3000-DP token to 0, so the next settle deletes it (DpZero) → [On Deletion].
    #[test]
    fn on_deletion_debuffs_opponent_and_token_leaves_game() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        let mut tok = inst(1, &["ST19-Familiar"]);
        tok.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-3000),
            crate::DurationData::ThisTurn, // §17-1-3-1: DP 0 → rule-check deletion
        ));
        g.players[0].battle = vec![tok];
        g.players[1].battle = vec![inst(2, &["T-FOE"])]; // 4000 DP opponent Digimon
        let mut e = Engine::new(g, &reg);
        // The settle deletes the 0-DP token → its [On Deletion] asks which opponent Digimon to weaken.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        let _ = e.answer_choice(Answer::Iids(vec![2]));
        let c = e.committed();
        // §4-21: a deleted token is removed from the game, NOT placed in the trash.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "token left the field"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "§4-21: a token leaves the GAME, not the trash"
        );
        // The opponent's 4000-DP Digimon is now at 1000 (-3000 for the turn).
        assert_eq!(
            effective_dp(c, &reg, 2),
            1000,
            "[On Deletion] -3000 DP applied to the opponent Digimon"
        );
    }
}
