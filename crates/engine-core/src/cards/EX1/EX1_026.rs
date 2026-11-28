//! EX1-026 Gatomon（テイルモン） — Digimon / Yellow / Lv.4 / DP 4000 / play 4 /
//!   digivolve Yellow 2 from Lv.3 / Champion / Vaccine / [Holy Beast].
//! [Effect] (none)
//! [Inherited] [When Attacking][Once Per Turn] If you have 3 or more security cards, 1 of your
//!   opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: Q3210 — the -2000 DP is a SNAPSHOT at activation: so long as you had ≥3 security cards WHEN
//!   the inherited effect activated, the -2000 persists to end of turn even if you later drop to ≤2.
//!
//! - inherited `[When Attacking][Once Per Turn]` (`ActiveAt::Inherited`, `once_per_turn: true`): read
//!   the controller's security count BEFORE emitting (the BT1-006 idiom, `.get`-guarded). If ≥3, a
//!   mandatory 1-target `Op::ModifyDp { -2000, ThisTurn }` on an opponent Digimon (skipped on an empty
//!   board). Q3210 is automatic: `Op::ModifyDp` lands the buff immediately, so it outlives a later
//!   security drop within the turn — no re-check on the modifier.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_026::DEBUFF;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let security = ctx.game.security_len(ctx.controller);
    if security < 3 {
        return Ok(Outcome::Nothing); // "If you have 3 or more security cards"
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX1-026",
    name: "テイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If you have 3 or more security cards, 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【アタック時】[ターンに1回]自分のセキュリティが3枚以上のとき、このターンの間、相手のデジモン1体のDPを-2000する。",
            "【攻擊時】［每回合1次］我方安全區有3張卡片以上時，在這個回合，對方1隻數碼寶貝的DP值-2000。",
            "【攻击时】[每回合1次]当我方持有3张或更多的安防卡牌时，本回合中，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 host sitting OVER Gatomon so the inherited [When Attacking] is live.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking] at 3 security: 1 opponent Digimon gets -2000 DP for the turn.
    #[test]
    fn debuffs_opponent_at_three_security() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-026", "T-HOST"])); // Gatomon under the attacker
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()]; // exactly 3
        g.players[1].battle.push(inst(20, &["T-FOE"])); // 5000 → 3000 after -2000
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
            3000,
            "5000 - 2000 (≥3 security)"
        );
    }

    // [When Attacking] at 2 security: no debuff (condition ≥3 false — no prompt).
    #[test]
    fn no_debuff_below_three_security() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-026", "T-HOST"]));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()]; // 2 < 3
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    picks += 1;
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(picks, 0, "no -2000 prompt below 3 security");
        assert_eq!(crate::effective_dp(c, &reg, 20), 5000, "unchanged");
    }
}
