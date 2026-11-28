//! BT4-003 Koromon（コロモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: [When Attacking][Once Per Turn] If you have 3 or fewer security cards, 1 of your
//!         opponent's Digimon gets -1000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! A Digi-Egg is always a digivolution card under the attacker, so its printed
//! `[When Attacking]` is an inherited effect (`ActiveAt::Inherited`): live while Koromon sits
//! under the attacking Digimon. `[Once Per Turn]` keyed on the inherited effect. The "if you
//! have 3 or fewer security cards" gate reads the controller's security count; on pass, a
//! mandatory single-target pick of an opponent Digimon → `Op::ModifyDp { -1000, ThisTurn }`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_003::DP_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT4-003",
    name: "コロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If you have 3 or fewer security cards, 1 of your opponent's Digimon gets -1000 DP for the turn.",
            "【アタック時】［ターンに1回］自分のセキュリティが3枚以下のとき、このターンの間、相手のデジモン1体のDPを-1000する。",
            "【攻擊時】［每回合1次］我方安全區有3張卡片以下時，在這個回合，對方1隻數碼寶貝的DP值-1000。",
            "【攻击时】[每回合1次]当我方持有的安防卡牌不多于3张时，本回合中，对方1只数码宝贝的DP-1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| {
                // "If you have 3 or fewer security cards".
                if ctx.game.security_len(ctx.controller) > 3 {
                    return Ok(Outcome::Nothing);
                }
                Ok(
                    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
                        Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                            iid,
                            delta: -1000,
                            duration: Duration::ThisTurn,
                        }]),
                        None => Outcome::Nothing,
                    },
                )
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn debuffs_opponent_when_security_low() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-003", "T-TOP"]));
        g.players[0].security = vec!["T-SEC".into()]; // 1 ≤ 3 ⇒ active
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            2000,
            "3000 - 1000 = 2000 for the turn"
        );
    }

    #[test]
    fn inactive_when_security_high() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-003", "T-TOP"]));
        g.players[0].security = vec!["T-SEC".into(); 4]; // 4 > 3 ⇒ inactive
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into(), "T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            3000,
            "no debuff when security > 3"
        );
    }
}
