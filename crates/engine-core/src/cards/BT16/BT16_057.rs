//! BT16-057 Mekanorimon（メカノリモン） — Digimon / Black / Lv.4 / DP 5000 / play 4 / digivolve Black 3 from Lv.3 /
//!   Champion / Virus / [Machine]·[DigiPolice].
//! [Effect] ＜Blocker＞＜Armor Purge＞
//!   [On Play] By placing 1 of your other Digimon with the [DigiPolice] trait as this Digimon's bottom
//!     digivolution card, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//!   [Your Turn] This Digimon with no digivolution cards can't attack.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_057::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt16_057::PLACE_GATE;
use crate::decision::prompt::catalog::bt16_057::SOURCE_PICK;

/// "1 of your OTHER Digimon with the [DigiPolice] trait" — the place-under cost candidates.
fn other_digipolice_sources(ctx: &Ctx, me: Iid) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().exclude(Some(me)))
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| crate::card_query::catalog::bt16_057::TRAIT_EXACT_1.matches(&d))
        })
        .collect()
}

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
        candidates: |ctx| {
            ctx.self_iid
                .clone()
                .clone()
                .map_or_else(Vec::new, |me| other_digipolice_sources(ctx, me))
        },
        prompt: &SOURCE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        // §15-8-3-7: the targets are read on the board the cost left behind. The placed source
        // is yours, so it is not in the opponent pool anyway.
        let dedigiv_targets: Vec<Iid> = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .collect();
        if dedigiv_targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let mut ops: Vec<Op> = Vec::new();
        if let Some(victim) = ctx
            .pick_from_iids_prompt(dedigiv_targets, 1, 1, &DEDIGIV_PICK)?
            .first()
            .cloned()
        {
            ops.push(Op::DeDigivolve {
                iid: victim,
                max: 1,
            });
        }
        Ok(ops_or_nothing(ops))
    }),
});

/// `[Your Turn]` self-restriction: THIS Digimon can't attack while it has no digivolution cards
/// (its own stack has only the top card). Reads the source instance's under-count.
fn no_digivolution_cant_attack_condition(pctx: &PersistentCtx) -> bool {
    // §4-3-2: a face-down digivolution card is a digivolution card.
    pctx.this_instance().is_some()
        && pctx
            .this_instance()
            .map_or(0, |instance| instance.digivolution_len())
            == 0
}

pub static CARD: CardDef = CardDef {
    number: "BT16-057",
    name: "メカノリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::DIGIPOLICE],
    properties: &[Property::Blocker, Property::ArmorPurge],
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
            "[On Play] By placing 1 of your other Digimon with the [DigiPolice] trait as this Digimon's bottom digivolution card, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
            "【登場時】特徴に「デジ対」を持つ他の自分のデジモン1体をこのデジモンの進化元の下に置くことで、相手のデジモン1体を≪退化1≫。",
            "【登場時】將我方1隻其他擁有「數對」特徵的數碼寶貝放置在此數碼寶貝的進化元下面，並將對方1隻數碼寶貝《退化1》。",
            "【登场时】可将我方另1只拥有“数码部队”特征的数码宝贝置于此数码宝贝的进化源最下方，并将对方的1只数码宝贝《退化1》。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: no_digivolution_cant_attack_condition,
            grants: &[Modifier::Restrict(Restriction::Attack)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK3: CardDef = CardDef {
        number: "T-B3",
        name: "Black3",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [DigiPolice] Digimon to place under (the cost source).
    static POLICE: CardDef = CardDef {
        number: "T-POL",
        name: "Policemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 over a Lv.3 (so ＜De-Digivolve 1＞ has something to strip).
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3",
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
    fn blocker_and_armor_purge_printed() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::ArmorPurge));
    }

    // [On Play]: PLAY Mekanorimon from hand (an [On Play] effect fires on PLAY, not digivolve) →
    // place a [DigiPolice] Digimon under self (cost), then ＜De-Digivolve 1＞ the opponent.
    #[test]
    fn on_play_places_police_and_de_digivolves() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &POLICE, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30; // the played Mekanorimon takes iid 30
        g.players[0].battle.push(inst(2, &["T-POL"])); // the [DigiPolice] to place (cost)
        g.players[0].hand = vec!["BT16-057".into()];
        g.players[1].battle.push(inst(10, &["T-O3", "T-O4"])); // opp Lv.4 over a Lv.3
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut digimon_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    if digimon_picks == 1 {
                        e.answer_choice(Answer::Iids(vec![2])) // place the [DigiPolice] (cost)
                    } else {
                        e.answer_choice(Answer::Iids(vec![10])) // De-Digivolve the opponent
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The placed [DigiPolice] left the field (now buried under Mekanorimon at iid 30).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the placed Digimon left the field"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 30)
            .expect("self");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-POL"),
            "placed at the bottom"
        );
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT16-057"),
            "Mekanorimon on top"
        );
        // The opponent's Lv.4 was ＜De-Digivolve 1＞d to its Lv.3.
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-O3"),
            "opponent ＜De-Digivolve 1＞d"
        );
    }

    // §15-7-5: the place-under cost is payable, so the gate is offered with no opponent Digimon —
    // the [DigiPolice] really goes under and the ＜De-Digivolve＞ half finds nothing.
    #[test]
    fn the_place_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &POLICE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-POL"])); // the cost source
        g.players[0].hand = vec!["BT16-057".into()];
        // the opponent controls nothing
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PLACE_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLACE_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is offered — a cost source exists");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost really was paid — the [DigiPolice] left the field"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 30)
                .expect("self")
                .stack()
                .first()
                .map(String::as_str),
            Some("T-POL"),
            "placed at the bottom"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // [Your Turn] no-digivolution-cards restriction: a top-only Mekanorimon can't attack; one with an
    // under-card is free to attack.
    #[test]
    fn no_digivolution_cards_cant_attack() {
        let reg = Registry::new(vec![&CARD, &BLACK3]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-057"])); // no digivolution cards
        g.players[0].battle.push(inst(2, &["T-B3", "BT16-057"])); // has a digivolution card under it
        let mods1 = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods1.contains(&Modifier::Restrict(Restriction::Attack)),
            "no under-cards → can't attack"
        );
        let mods2 = crate::collect_modifiers(&g, &reg, 2);
        assert!(
            !mods2.contains(&Modifier::Restrict(Restriction::Attack)),
            "has under-cards → can attack"
        );
    }
}
