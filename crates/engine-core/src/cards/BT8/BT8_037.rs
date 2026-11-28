//! BT8-037 Dinohyumon（ディノヒューモン） — Yellow/Red Digimon, Lv.4, DP 5000, play cost 5, Champion, [Dragonkin], Data.
//! Digivolve: Yellow/Red Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [When Attacking] 1 of your opponent's Digimon gets -1000 DP for the turn.
//! Security: (none)
//!
//! - digivolve: "YellowRed 2 from Lv.3" = a 2-colour card's requirement satisfied by a Lv.3 source
//!   of EITHER colour (§8-1-2-1 OR), encoded as TWO single-colour lines (the ST10-04 convention;
//!   `digivolve_line_ok` ANDs a line's `colors`, so `&[Yellow, Red]` would wrongly demand a
//!   dual-colour source).
//! - Inherited box (`When::WhenAttacking`, `ActiveAt::Inherited`, fires when the Digimon carrying
//!   this card attacks): a mandatory 1-target -1000 DP for the turn (`Op::ModifyDp { delta: -1000,
//!   ThisTurn }`). Empty opponent board ⇒ no candidate ⇒ no-op (the BT3-033/035 idiom).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_037::DEBUFF_TARGET;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -1000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT8-037",
    name: "ディノヒューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    // oracle: "YellowRed 2 from Lv.3" — a Lv.3 source of EITHER colour (§8-1-2-1 OR).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] 1 of your opponent's Digimon gets -1000 DP for the turn.",
            "【アタック時】このターンの間、相手のデジモン1体をDP-1000。",
            "【攻擊時】此回合內，對方1隻數碼寶貝的DP值-1000。",
            "【攻击时】本回合中，对方1只数码宝贝的DP-1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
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
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The inherited box fires when the carrier (a Digimon stacked OVER Dinohyumon) attacks: one
    // opponent Digimon drops 1000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_one() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT8-037", "T-TOP"])); // Dinohyumon under the attacker
        g.players[1].battle.push(inst(20, &["T-FOE"]));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            4000,
            "5000 - 1000"
        );
    }
}
