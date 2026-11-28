//! BT10-038 Sanzomon（サンゾモン） — Yellow Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Monk], Vaccine.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [When Digivolving] 1 of your opponent's Digimon gains ＜Security Attack -1＞ until the end
//!         of your opponent's turn. (This Digimon checks 1 fewer security cards.)
//! Inherited: [When Attacking][Once Per Turn] 1 of your opponent's Digimon gains ＜Security Attack -1＞
//!            until the end of your opponent's turn.
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]` and effect[1] inherited `[When Attacking][Once Per Turn]` share
//!   one body: a mandatory 1-target grant of `Kw::SecurityAttack(-1)` "until their turn ends"
//!   (`until_their_turn_end` reads the live turn). No opponent Digimon ⇒ skip.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_038::SEC_MINUS_TARGET;

fn give_one_sec_minus(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_MINUS_TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::SecurityAttack(-1),
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT10-038",
    name: "サンゾモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MONK],
    effect_texts: &[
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
                "[When Digivolving] 1 of your opponent's Digimon gains ＜Security Attack -1＞ until the end of your opponent's turn. (This Digimon checks 1 fewer security cards.)",
                "【進化時】次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。",
                "【進化時】在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。",
                "【进化时】直到下个对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] 1 of your opponent's Digimon gains ＜Security Attack -1＞ until the end of your opponent's turn. (This Digimon checks 1 fewer security cards.)",
                "【アタック時】[ターンに1回]次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。",
                "【攻擊時】［每回合1次］在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。",
                "【攻击时】[每回合1次]直到下个对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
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
                run: |ctx| give_one_sec_minus(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| give_one_sec_minus(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] grants 1 opponent Digimon ＜Security Attack -1＞.
    #[test]
    fn when_digivolving_grants_sec_minus_one() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC4"])];
        g.players[0].hand = vec!["BT10-038".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 draw
        g.players[1].battle = vec![inst(20, &["T-FOE"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 20, Property::SecurityAttack(-1)),
            "the opponent Digimon gained ＜Security Attack -1＞ from [When Digivolving]"
        );
    }

    // Inherited [When Attacking]: a buried Sanzomon grants 1 opponent Digimon ＜Security Attack -1＞.
    #[test]
    fn inherited_when_attacking_grants_sec_minus_one() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["BT10-038", "T-SRC4"])]; // Sanzomon buried, 5000 host attacks
        g.players[1].battle = vec![inst(20, &["T-FOE"])];
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 20, Property::SecurityAttack(-1)),
            "the opponent Digimon gained ＜Security Attack -1＞ from the inherited box"
        );
    }
}
