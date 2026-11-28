//! EX1-032 Magnadramon（ホーリードラモン） — Digimon / Yellow / Lv.6 / DP 11000 / play 12 / Mega / Vaccine /
//!   [Holy Dragon]/[Four Great Dragons].
//! Digivolve: Yellow Lv.5: Cost 3.
//! [Effect]
//!   [When Digivolving] You may trash the top card of your security stack to unsuspend this Digimon.
//!   [When Attacking][Once Per Turn] If you have 3 or fewer security cards, ＜Recovery +1 (Deck)＞.
//!     (Place the top card of your deck on top of your security stack.)
//! Inherited / Security: (none)
//!
//! References: Q3217, §16-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_032::TRASH_GATE;

const WHEN_DIGIVOLVING_TRASH_TO_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        let has_security = ctx.game.security_len(ctx.controller) > 0;
        if !has_security {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

fn security_le_3(ctx: &Ctx) -> bool {
    ctx.game.security_len(ctx.controller) <= 3
}

fn when_attacking_recovery(ctx: &Ctx) -> RunResult {
    if !security_le_3(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-032",
    name: "ホーリードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If you have 3 or fewer security cards, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【アタック時】［ターンに1回］自分のセキュリティが3枚以下のとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
                "【攻擊時】［每回合1次］我方安全區有3張卡片以下時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【攻击时】[每回合1次]当我方持有的安防卡牌不多于3张时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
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
                "[When Digivolving] You may trash the top card of your security stack to unsuspend this Digimon.",
                "【進化時】自分のセキュリティを上から1枚破棄することで、このデジモンをアクティブにする。",
                "【進化時】從我方安全區最上面廢除1張卡片，此數碼寶貝置為活動狀態。",
                "【进化时】可丢弃我方安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_TRASH_TO_UNSUSPEND_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(security_le_3)),
                run: |ctx| when_attacking_recovery(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: accepting the gate trashes the top security card and unsuspends Magnadramon.
    #[test]
    fn when_digivolving_trashes_security_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &BASE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        let mut src = inst(1, &["T-Y5"]);
        src.suspended = true; // digivolve onto a suspended source → still suspended after
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX1-032".into()];
        g.players[0].deck = vec!["T-SEC".into()]; // §8-1-3 draw
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "top security trashed as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Magnadramon unsuspended"
        );
    }

    // [When Digivolving]: declining the gate leaves security untouched.
    #[test]
    fn when_digivolving_may_decline() {
        let reg = Registry::new(vec![&CARD, &BASE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-Y5"]));
        g.players[0].hand = vec!["EX1-032".into()];
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[0].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].security.len(),
            1,
            "declined → nothing trashed"
        );
    }

    // [When Attacking]: with 3 or fewer security cards, ＜Recovery +1 (Deck)＞ adds one card on top.
    #[test]
    fn when_attacking_recovers_when_security_low() {
        let reg = Registry::new(vec![&CARD, &BASE, &SEC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-Y5", "EX1-032"]));
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()]; // 2 ≤ 3 ⇒ recover
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].security.len(),
            3,
            "＜Recovery +1 (Deck)＞ placed 1 card on top of security"
        );
    }

    // [When Attacking]: with more than 3 security cards, the condition fails ⇒ no recovery.
    #[test]
    fn when_attacking_skips_recovery_when_security_high() {
        let reg = Registry::new(vec![&CARD, &BASE, &SEC, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-Y5", "EX1-032"]));
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[0].security = vec!["T-SEC".into(); 4]; // 4 > 3 ⇒ no recovery
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].security.len(),
            4,
            "no recovery above 3 security"
        );
    }
}
