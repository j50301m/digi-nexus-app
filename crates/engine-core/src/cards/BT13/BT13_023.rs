//! BT13-023 Jellymon（ジェリーモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / digivolve Blue 0 from Lv.2
//! Traits: Mollusk · Form Rookie · Attribute Data
//! [Effect] ＜Evade＞ (When this Digimon would be deleted, you may suspend it to prevent that
//!   deletion).
//! [Inherited] [When Attacking] Trash the bottom digivolution card of 1 of your opponent's Digimon.
//! [Security] (none)
//!
//! References: §16-22.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_023::TRASH_PICK;

fn attacking_trash_bottom(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_from_iids_prompt(cands, 1, 1, &TRASH_PICK)?.first() {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
            iid: iid.clone(),
            count: Declared::Fixed(1),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT13-023",
    name: "ジェリーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK],
    properties: &[Property::Evade],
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
            "[When Attacking] Trash the bottom digivolution card of 1 of your opponent's Digimon.",
            "【アタック時】相手のデジモン1体の進化元を、下から1枚破棄する。",
            "【攻擊時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
            "【攻击时】丢弃对方1只数码宝贝最下方的1张进化源。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| attacking_trash_bottom(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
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

    #[test]
    fn has_printed_evade() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT13-023"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Evade),
            "printed ＜Evade＞"
        );
    }

    #[test]
    fn inherited_attacking_trashes_bottom_dv_card() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        // Jellymon as a digivolution card under a Lv.4 carrier (its inherited box live).
        g.players[0].battle.push(inst(1, &["BT13-023", "T-CAR"]));
        g.players[1].battle.push(inst(10, &["T-UND", "T-OPP"])); // bottom = Undermon
        let mut e = Engine::new(g, &reg);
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
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned()
            .unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-OPP".to_string()],
            "the bottom dv-card was trashed"
        );
    }
}
