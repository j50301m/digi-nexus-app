//! EX2-016 Gorillamon（ゴリモン） — Digimon / Blue / Lv.4 / DP 5000 / play 6 /
//!   digivolve Blue 2 from Lv.3 / Champion / Data / [Beastkin].
//! [Effect] [On Play] You may play 1 level 3 Digimon card from 1 of your blue Digimon's
//!   digivolution cards without paying its memory cost.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_016::PLAY_GATE;
use crate::decision::prompt::catalog::ex2_016::UNDER_PICK;

/// The eligible under-cards of `inst` as (stack index, card) — the pick list.
fn eligible_under_cards(ctx: &Ctx, inst: InstanceRead<'_>) -> Vec<(usize, CardId)> {
    inst.under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(3)
        })
        .map(|(pos, source_id, _d)| (pos, source_id.to_string()))
        .collect()
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    let cands: Vec<(Iid, usize, CardId)> = digimon_instances(ctx, Filter::your_digimon())
        .filter(|inst| {
            ctx.game
                .effective_colors(ctx.registry, &inst.iid())
                .contains(&Color::Blue)
        })
        .flat_map(|inst| {
            eligible_under_cards(ctx, inst)
                .into_iter()
                .map(move |(slot, card)| (inst.iid(), slot, card))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let picked = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_locations_prompt(
                &cands
                    .iter()
                    .map(|&(ref host, position, _)| (host.clone(), position))
                    .collect::<Vec<_>>(),
                (1, 1),
                &UNDER_PICK,
            ),
        )?;
        let Some(selected) = picked.first().cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-016",
    name: "ゴリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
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
            "[On Play] You may play 1 level 3 Digimon card from 1 of your blue Digimon's digivolution cards without paying its memory cost.",
            "【登場時】青の自分のデジモン1体の進化元から、Lv.3のデジモンカード1枚をコストを支払わずに登場できる。",
            "【登場時】從我方1隻藍色數碼寶貝的進化元中，1張Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
            "【登场时】可以从我方1只蓝色数码宝贝的进化源中，不支付费用登场1张Lv.3的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_HOST: CardDef = CardDef {
        number: "T-BHOST",
        name: "BlueHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED_HOST: CardDef = CardDef {
        number: "T-RHOST",
        name: "RedHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &BLUE_HOST, &RED_HOST, &LV3, &FILL])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX2-016".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g
    }

    // [On Play]: a blue host holding a Lv.3 under-card → gate yes, pick host, pick under-card,
    // play it as a new Digimon for free.
    #[test]
    fn plays_lv3_from_blue_host_free() {
        let reg = reg();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-LV3", "T-BHOST"]));
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Gorillamon costs 6; the played Lv.3 is free → only 6 spent.
        assert_eq!(before_mem - c.memory, 6, "only Gorillamon's own cost paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-LV3".to_string()]),
            "the Lv.3 was played as a new Digimon"
        );
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack(),
            vec!["T-BHOST".to_string()],
            "under-card removed"
        );
    }

    // A RED host with a Lv.3 under-card is not eligible (not "blue"); no other host ⇒ no gate.
    #[test]
    fn red_host_is_not_offered() {
        let reg = reg();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-LV3", "T-RHOST"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no blue host with an eligible under-card ⇒ no decision"
        );
    }
}
