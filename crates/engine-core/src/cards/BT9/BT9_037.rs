//! BT9-037 Nefertimon（ネフェルティモン） — Yellow Digimon, Lv.4, DP 5000, play cost 5, Armor Form, [Holy Beast], Free.
//! Digivolve: Yellow Lv.3: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 if name contains [Gatomon]
//!         ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this
//!           Digimon to prevent that deletion.)
//!         [When Attacking] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §2-3-1-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_037::DEBUFF_PICK;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DEBUFF_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-037",
    name: "ネフェルティモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Armor,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 if name CONTAINS [Gatomon].
        DigivolveReq {
            cost: 0,
            name: Some("テイルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] 1 of your opponent’s Digimon gets -2000 DP for the turn.",
            "【アタック時】このターンの間、相手のデジモン1体をDP-2000。",
            "【攻擊時】此回合內，對方1隻數碼寶貝的DP值-2000。",
            "【攻击时】本回合中，对方1只数码宝贝的DP-2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A "Gatomon (X Antibody)"-style source: name CONTAINS "Gatomon" (off-colour so only the
    // name-contains armor line satisfies).
    static GATOMON_X: CardDef = CardDef {
        number: "T-GATOX",
        name: "テイルモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Digivolve] 0 if name contains [Gatomon] (armor): an off-colour "Gatomon (X Antibody)" source
    // digivolves up for 0. Then [When Attacking] -2000 to an opponent Digimon.
    #[test]
    fn armor_evo_then_when_attacking_debuff() {
        let reg = Registry::new(vec![&CARD, &GATOMON_X, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-GATOX"]));
        g.players[0].hand = vec!["BT9-037".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        // Armor name-contains line (cost 0) is the only satisfied one.
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "digivolve cost 0 from the Gatomon-name source"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-037"))
        );
        // Now attack the player → the [When Attacking] debuff fires.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            4000,
            "6000 - 2000"
        );
    }

    // ＜Armor Purge＞ is printed.
    #[test]
    fn has_armor_purge() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT9-037"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::ArmorPurge));
    }
}
