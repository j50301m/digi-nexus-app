//! ST19-15 Noble Family Arts（ノーブルファミリアーツ） — Yellow Option, play cost 5, [LIBERATOR].
//! Effect: [Main] 1 of your opponent's Digimon gets -6000 DP for the turn. If there are 3 or more
//!         Digimon, it further gets -6000 DP.
//! Security: [Security] Activate this card's [Main] effects.
//!
//! - effect[0] `[Main]`: -6000 DP to 1 opponent Digimon (a further -6000 if there are 3+ Digimon in
//!   play — total -12000).
//! - effect[1] `[Security]`: re-runs the same `[Main]` body (the security owner is the controller, so
//!   "your opponent" is the attacker).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st19_15::DEBUFF;

fn debuff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)? else {
        return Ok(Outcome::Nothing);
    };
    // "If there are 3 or more Digimon" — count all field Digimon (both players, §4-3-1 incl. egg).
    let total = ctx.all_digimons(Filter::any_digimon()).len();
    let delta = if total >= 3 { -12000 } else { -6000 };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST19-15",
    name: "ノーブルファミリアーツ",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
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
                "[Main] 1 of your opponent's Digimon gets -6000 DP for the turn. If there are 3 or more Digimon, it further gets -6000 DP.",
                "【メイン】ターン終了まで、相手のデジモン1体をDP-6000。デジモンが3体以上いるなら、このDPマイナス効果の数値-6000。",
                "【主要】在回合結束前，對方1隻數碼寶貝的DP值-6000。若場上存在數碼寶貝3隻以上，此DP值減少效果的數值-6000。",
                "【主要】直到回合结束为止，对方1只数码宝贝的DP-6000。若场上存在3只或更多数码宝贝，则此DP减少效果的数值再-6000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| debuff(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: with fewer than 3 Digimon in play, -6000 DP to a chosen opponent Digimon (8000 → 2000).
    #[test]
    fn main_weakens_opponent_digimon_by_6000() {
        let reg = Registry::new(vec![&CARD, &YEL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST19-15".into()];
        g.players[0].battle = vec![inst(1, &["T-YEL"])]; // yellow → §4-22 colour requirement met
        g.players[1].battle = vec![inst(2, &["T-FOE"])]; // 8000 DP foe (2 Digimon total < 3)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            effective_dp(e.committed(), &reg, 2),
            2000,
            "-6000 DP applied (8000 → 2000)"
        );
    }

    // box #1 [Security]: checked on the opponent's attack, the same body weakens the ATTACKER (the
    // security owner is the controller, so "your opponent" is the attacking player).
    #[test]
    fn security_weakens_the_attacker() {
        let reg = Registry::new(vec![&CARD, &YEL, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.next_iid = 10;
        g.players[1].battle = vec![inst(2, &["T-FOE"])]; // the 8000-DP attacker
        g.players[0].security = vec!["ST19-15".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            effective_dp(c, &reg, 2),
            2000,
            "the [Security] effect applied -6000 DP to the attacker (8000 → 2000)"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the security card checked"
        );
    }
}
