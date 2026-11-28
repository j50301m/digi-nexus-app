//! BT10-035 Darcmon（ダルクモン） — Yellow Digimon, Lv.4, DP 4000, play cost 5, Champion, [Angel], Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] 1 of your opponent's Digimon gains ＜Security Attack -1＞
//!            until the end of your opponent's turn. (This Digimon checks 1 fewer security cards.)
//! Security: (none)
//!
//! - inherited `[When Attacking][Once Per Turn]`: a mandatory 1-target grant of `Kw::SecurityAttack(-1)`
//!   "until their turn ends" (`until_their_turn_end` reads the live turn). No opponent Digimon ⇒ skip.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_035::SEC_MINUS_TARGET;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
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
    number: "BT10-035",
    name: "ダルクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANGEL],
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
            "[When Attacking][Once Per Turn] 1 of your opponent's Digimon gains ＜Security Attack -1＞ until the end of your opponent's turn. (This Digimon checks 1 fewer security cards.)",
            "【アタック時】[ターンに1回]次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。",
            "【攻擊時】［每回合1次］在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。",
            "【攻击时】[每回合1次]直到下个对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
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
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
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

    // Inherited [When Attacking]: the host attacks, 1 chosen opponent Digimon gains ＜Sec A. -1＞.
    #[test]
    fn inherited_when_attacking_grants_sec_minus_one() {
        let reg = Registry::new(vec![&CARD, &FOE, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        // Darcmon buried, a 3000 host on top (an attacker).
        g.players[0].battle = vec![inst(1, &["BT10-035", "T-FOE"])];
        g.players[1].battle = vec![inst(20, &["T-FOE"])]; // the grant target
        g.players[1].security = vec!["T-LOW".into()]; // 1000 — attacker survives the check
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
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 20, Property::SecurityAttack(-1)),
            "the chosen opponent Digimon gained ＜Security Attack -1＞"
        );
    }

    // No opponent Digimon ⇒ the inherited pick auto-skips.
    #[test]
    fn inherited_skips_on_empty_board() {
        let reg = Registry::new(vec![&CARD, &FOE, &LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["BT10-035", "T-FOE"])];
        g.players[1].security = vec!["T-LOW".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut digimon_picks = 0;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(digimon_picks, 0, "no target ⇒ never prompts");
    }
}
