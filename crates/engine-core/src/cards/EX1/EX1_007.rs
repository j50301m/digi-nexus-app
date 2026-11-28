//! EX1-007 Megadramon（メガドラモン） — digimon / red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Cyborg].
//! Digivolve: colors red·black; cost 3; level 4.
//! Effect: 【登場時】DP3000以下の相手のデジモン2体までを消滅させる。
//! Inherited: 【自分のターン】このデジモンが特徴に「マシーン型」を持つ間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_007::DELETE_PROMPT;

fn on_play_delete(ctx: &Ctx) -> RunResult {
    let targets = ctx.pick_digimons_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
        0,
        2,
        &DELETE_PROMPT,
    )?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets }.into_ops(),
    ))
}

/// Inherited ＜Security Attack +1＞ while the recipient Digimon's TOP card has the [Machine] trait.
fn machine_security_attack_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::ex1_007::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-007",
    name: "メガドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Delete up to 2 of your opponent's Digimon with 3000 DP or less.",
            "【登場時】DP3000以下の相手のデジモン2体までを消滅させる。",
            "【登場時】消滅對方至多2隻DP值3000以下的數碼寶貝。",
            "【登场时】消灭对方最多2只DP不高于3000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_delete(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: machine_security_attack_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WEAK: CardDef = CardDef {
        number: "T-WK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A [Machine]-trait Lv.6 top for the inherited grant test.
    static MACHINE_TOP: CardDef = CardDef {
        number: "T-MCH",
        name: "Machinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_deletes_up_to_two_le_3000() {
        let reg = Registry::new(vec![&CARD, &WEAK, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX1-007".into()];
        g.players[1].battle.push(inst(10, &["T-WK"])); // 3000 → eligible
        g.players[1].battle.push(inst(11, &["T-WK"])); // eligible
        g.players[1].battle.push(inst(12, &["T-BG"])); // 9000 → not eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10, 11], "only the two ≤3000 offered");
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[1].battle.len(), 1, "the two ≤3000 deleted");
        assert_eq!(c.players[1].battle[0].iid, 12, "the 9000 survives");
    }

    #[test]
    fn inherited_security_attack_while_machine_top_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &MACHINE_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(inst(1, &["EX1-007", "T-MCH"])); // [Machine] top → grant
        g.players[0].battle.push(inst(2, &["EX1-007", "T-PLN"])); // no [Machine] → no grant
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "[Machine] ⇒ Sec A.+1"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::SecurityAttack(1)),
            "no [Machine] ⇒ none"
        );
        // [Your Turn] only.
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "off on opponent's turn"
        );
    }

    #[test]
    fn two_digivolve_lines_red_and_black() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
    }
}
