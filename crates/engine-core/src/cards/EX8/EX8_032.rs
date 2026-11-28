//! EX8-032 Apemon（ハヌモン） — Yellow Digimon, Lv.4, DP 4000, play cost 3, Champion, Vaccine, [Beastkin][NSo].
//! Digivolve: Yellow Lv.3: Cost 2 (printed same-colour cost-area line).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[NSo] trait: Cost 2 (trait-gated line).
//! [Effect] (none — no printed main effect)
//! [Inherited]
//!   [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//!
//! - digivolve: the printed Yellow Lv.3 line (`colors:[Yellow]`) + the [Special Digivolution
//!   Condition] trait-gated line (no colours, [NSo] required) — both cost 2.
//! - inherited `[When Attacking][Once Per Turn]`: 1 opponent Digimon gets -2000 DP for the turn
//!   (`Op::ModifyDp { delta: -2000, Duration::ThisTurn }`) — mandatory pick, no candidate ⇒ no prompt.
//!   Same box as EX6-032 Lopmon (identical wording).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_032::DEBUFF_PICK;

/// Inherited `[When Attacking][Once Per Turn]`: 1 opponent Digimon gets -2000 DP for the turn.
fn inherited_debuff(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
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
    number: "EX8-032",
    name: "ハヌモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed same-colour cost-area line: Yellow Lv.3 cost 2.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[NSo] trait: Cost 2 (trait-gated, no colours).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["NSo"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::NSO],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
            "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
            "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
            "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_debuff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 top so Apemon's INHERITED [When Attacking] is live (buried under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static NSO_LV3: CardDef = CardDef {
        number: "T-NLV3",
        name: "Nsolv3",
        card_type: CardType::Digimon,
        colors: &[Color::Purple], // off-colour: reaches Apemon only via the [NSo] trait line
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    static YELLOW_LV3: CardDef = CardDef {
        number: "T-YLV3",
        name: "Yellowlv3",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_yellow_and_nso_cost_2() {
        // Both the Yellow Lv.3 line and the [NSo] trait line are cost 2; the trait line is colourless.
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no multi-colour DigivolveReq"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors.is_empty() && r.traits == ["NSo"] && r.cost == 2)
        );
    }

    #[test]
    fn digivolve_from_off_colour_nso_lv3_via_trait_line() {
        let reg = Registry::new(vec![&CARD, &NSO_LV3, &YELLOW_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-NLV3"])); // purple [NSo] Lv.3
        g.players[0].hand = vec!["EX8-032".into()];
        g.players[0].deck = vec!["T-YLV3".into()]; // §8-1-3 draw
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an off-colour [NSo] Lv.3 is a source via the trait line"
        );
    }

    // Inherited [When Attacking]: 1 opponent Digimon gets -2000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_2000() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle = vec![inst(1, &["EX8-032", "T-TOP"])]; // Apemon buried under a Lv.5 top
        g.players[1].battle = vec![inst(10, &["T-FOE"])];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-2000))),
            "-2000 DP applied to the opponent's Digimon"
        );
    }
}
