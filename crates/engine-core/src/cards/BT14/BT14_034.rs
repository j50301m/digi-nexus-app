//! BT14-034 Sukamon（スカモン） — Digimon / Yellow,Black / Lv.4 / DP 1000 / play 3 /
//!   digivolve Yellow,Black 2 from Lv.3
//! Traits: Abnormal · Form Champion · Attribute Virus
//! [Effect] (none)
//! [Inherited] [On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.
//! [Security] [Security] At the end of the battle, play this card without paying the cost.
//! (no official Q&A for this card)
//!
//! - `[Security]` = the O3 end-of-battle play (`Op::PlayThisSecurityCardEndOfBattle`, ST7-06 / ST20-05
//!   pattern): the revealed Sukamon first fights its §13-1-8-3 Security-Digimon battle, then is
//!   played for free at the end of that battle. `When::Security` + `ActiveAt::Security`.
//! - inherited `[On Deletion]`: a mandatory 1-target -3000 DP for the turn (empty board ⇒ skip).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_034::DEBUFF;

fn security_play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -3000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT14-034",
    name: "スカモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ABNORMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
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
        },
        EffectText {
            passive: &[],
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_at_end_of_battle(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Security]: the revealed Sukamon fights its security battle (1000 vs a 3000 attacker → it
    // loses the battle and is deleted as the §13-1-8-3 checker), so it is NOT played. Drive the
    // simpler "survives → played" by giving the checker enough DP... but Sukamon is 1000 DP, so
    // instead verify the [Security] effect emits the end-of-battle play marker via a weak attacker.
    #[test]
    fn security_plays_self_at_end_of_battle_when_it_wins() {
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5; // p0's turn → memory on p0's side so the attack is legal (§16-16)
        g.next_iid = 10;
        // A weak (but >0 DP — a 0-DP Digimon is auto-deleted by the §17-1-3-1 rule check before it can
        // battle) attacker: 3000 − 2500 = 500 DP, so the 1000-DP Sukamon wins the security battle and
        // is played at the end of the battle.
        let mut atk = inst(1, &["T-ATK"]);
        atk.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-2500),
            crate::DurationData::ThisTurn, // 3000 - 2500 = 500 DP attacker, loses to Sukamon's 1000
        ));
        g.players[0].battle.push(atk);
        g.players[1].security = vec![SecCard::down("BT14-034".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT14-034")),
            "Sukamon was played to its owner's field at the end of the battle"
        );
        assert!(
            !c.players[1].trash.iter().any(|t| t == "BT14-034"),
            "not trashed"
        );
    }

    // Inherited [On Deletion]: a chosen opponent Digimon gets -3000 DP for the turn.
    #[test]
    fn inherited_on_deletion_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        // Sukamon as a digivolution card under a host; drive a §17 deletion of the host by 0 DP.
        let mut host = inst(1, &["BT14-034", "T-ATK"]);
        host.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-3000),
            crate::DurationData::ThisTurn, // host (3000) → 0 DP → rule-check deletion
        ));
        g.players[0].battle.push(host);
        g.players[1].battle.push(inst(20, &["T-ATK"])); // the -3000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            0,
            "opponent got -3000 (3000 → 0)"
        );
    }
}
