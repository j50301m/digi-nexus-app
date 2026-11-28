//! BT5-047 Palmon（パルモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Vegetation], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [On Deletion] Place 1 [Palmon] from your trash under 1 of your green Digimon at the
//!         bottom of its digivolution cards.
//! Inherited: (none)
//! Security: (none)
//!
//! [On Deletion]: place 1 [Palmon]-named card from your trash UNDER a chosen green Digimon as its
//! BOTTOM digivolution card (`Op::PlaceTrashCardsUnder` — §4-4-2, not a digivolution so no [When
//! Digivolving]). Two picks: a green Digimon host (`your_digimon().color(Green)`) and a [Palmon] in
//! trash (`pick_cards` over the trash, filtered to [Palmon] by building candidate indices). Q1333:
//! the just-deleted Palmon is itself in the trash snapshot at [On Deletion] resolution, so it is a
//! valid source. If there is no eligible host or no [Palmon] in trash, the effect does nothing
//! (each leg can fail closed independently — both are needed to place).

use crate::card_query::catalog::bt5_047 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_047::HOST_PICK;
use crate::decision::prompt::catalog::bt5_047::SOURCE_PICK;

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // [Palmon]-named cards in the trash (alias-aware). Q1333: the just-deleted Palmon is here too.
    let palmon_indices: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_PALMON.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    let hosts = ctx.all_digimons(Filter::your_digimon().color(Color::Green));
    if palmon_indices.is_empty() || hosts.is_empty() {
        return Ok(Outcome::Nothing); // can't place without both a source and a host
    }
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    // Pick WHICH [Palmon] in the trash via an explicit candidate-card list (the trash may hold other
    // cards too, so an over-the-whole-zone pick wouldn't restrict to [Palmon]).
    let opts: Vec<CardId> = palmon_indices
        .iter()
        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
        .collect();
    let Some(&choice) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &SOURCE_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&trash_index) = palmon_indices.get(choice) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Choose,
        player: p,
        host,
        indices: vec![trash_index],
        below_top: false, // §4-4-2 bottom digivolution card
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-047",
    name: "パルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Place 1 [Palmon] from your trash under 1 of your green Digimon at the bottom of its digivolution cards.",
            "【消滅時】自分のトラッシュから、「パルモン」1枚を緑の自分のデジモン1体の進化元の1番下に置く。",
            "【消滅時】從我方廢卡區中，將1張「巴魯獸」放在我方1隻綠色數碼寶貝的進化元最下面。",
            "【消灭时】从我方的废弃区中，将1张“巴鲁兽”置于我方1只绿色数码宝贝的进化源最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_HOST: CardDef = CardDef {
        number: "T-GH",
        name: "GreenHost",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SUICIDE: CardDef = CardDef {
        number: "T-SUI",
        name: "Suimon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Q1333: deleting Palmon → the SAME Palmon (now in trash) can be placed under a green host at the
    // bottom of its digivolution cards.
    #[test]
    fn on_deletion_places_self_palmon_under_green() {
        let reg = Registry::new(vec![&CARD, &GREEN_HOST, &SUICIDE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "BT5-047")); // Palmon — gets deleted, lands in trash
        g.players[0].battle.push(inst(2, "T-SUI")); // the deleter
        g.players[0].battle.push(inst(3, "T-GH")); // the green host
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![3])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 3).unwrap();
        assert_eq!(
            host.stack(),
            vec!["BT5-047".to_string(), "T-GH".to_string()],
            "Palmon placed at the BOTTOM of the green host's digivolution cards"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT5-047"),
            "the Palmon left the trash"
        );
    }
}
