//! EX12-001 Nyaromon（ニャロモン） — Digi-Egg / Yellow / Lv.2 / In-Training / [Lesser]/[VB].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [End of Your Turn] This [VB] trait Digimon and any of your other Digimon may DNA digivolve
//!   into a [VB] trait Digimon card in the hand. Then, that DNA digivolved Digimon may attack.
//! [Security] (none)
//! Q&A: Q6722 — after the DNA + rider attack, the result's [When Digivolving] and
//!   [When Attacking] trigger simultaneously and the player picks the order.
//!
//! References: Q6724.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_001::GROUP_OTHER_DIGIMON;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_001::GROUP_THIS_DIGIMON;

use crate::decision::prompt::catalog::ex12_001::DNA_GATE;
use crate::decision::prompt::catalog::ex12_001::DNA_SET_PROMPT;

/// inherited `[End of Your Turn]`: the [VB]-trait host + 1 other may DNA digivolve into a
/// [VB]-trait hand Digimon card; the result may then attack (the NEW-6 rider).
fn end_of_turn_vb_dna(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of YOUR Turn] only
    }
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "This [VB] trait Digimon" — the carrier must CURRENTLY have [VB] (board rule-trait view).
    if !ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::ex12_001::TRAIT_EXACT_1),
        )
        .contains(&host)
    {
        return Ok(Outcome::Nothing);
    }
    if ctx
        .all_digimons(Filter::your_digimon().exclude(Some(host.clone())))
        .is_empty()
    {
        return Ok(Outcome::Nothing); // no second source
    }
    // Hand candidates: a [VB] trait Digimon card that prints [DNA Digivolve] (Q6724 — a card
    // without the req can never be DNA digivolved into; the op re-validates the req itself).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && !d.dna().is_empty()
                    && crate::card_query::catalog::ex12_001::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // ONE window: the hand target + the host (a preselected sole-option slot showing the
        // whole set) + the other source.
        let partners: Vec<DnaSourceCand> = ctx
            .all_digimons(Filter::your_digimon().exclude(Some(host.clone())))
            .into_iter()
            .map(DnaSourceCand::Field)
            .collect();
        let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: cands,
            },
            DnaSourceSlots::Slots {
                slots: [vec![DnaSourceCand::Field(host)], partners],
                headings: [GROUP_THIS_DIGIMON.clone(), GROUP_OTHER_DIGIMON.clone()],
            },
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DnaDigivolve {
            hand_idx,
            sources,
            then: Some(DnaThen::MayAttack),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-001",
    name: "ニャロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::VB],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Your Turn]",
            "【自分のターン終了時】",
            "【我方回合結束時】",
            "【我方的回合结束时】",
        )),
        text: PromptText::new(
            "[End of Your Turn] This [VB] trait Digimon and any of your other Digimon may DNA digivolve into a [VB] trait Digimon card in the hand. Then, that DNA digivolved Digimon may attack.",
            "【自分のターン終了時】特徴「VB」を持つこのデジモンと他の自分のデジモンで、手札の特徴「VB」を持つデジモンカードにジョグレス進化できる。その後、ジョグレス進化したそのデジモンでアタックできる。",
            "【我方回合結束時】可將擁有「VB」特徵的此數碼寶貝和我方其他數碼寶貝，合體進化成手牌中擁有「VB」特徵的數碼寶貝卡。之後，可使用合體進化的該數碼寶貝進行攻擊。",
            "【我方的回合结束时】可以将拥有“VB”特征的此数码宝贝和我方其它数码宝贝，合步进化成手牌中拥有“VB”特征的数码宝贝卡牌。此后，可以用合步进化成的该数码宝贝进行攻击。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| end_of_turn_vb_dna(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The [VB]-trait carrier (a yellow Lv.3 — the left DNA source).
    static VBHOST: CardDef = CardDef {
        number: "T-VBHOST1",
        name: "T-VBHOST1",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    // A trait-less carrier (the negative host gate).
    static PLAINHOST: CardDef = CardDef {
        number: "T-PLAIN1",
        name: "T-PLAIN1",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The other DNA source (a red Lv.3).
    static OTHER: CardDef = CardDef {
        number: "T-OTHER1",
        name: "T-OTHER1",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The [VB] DNA target in hand (yellow Lv.3 + red Lv.3: cost 0).
    static DNATGT: CardDef = CardDef {
        number: "T-DNATGT1",
        name: "T-DNATGT1",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::VB],
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(3),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(3),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL1",
        name: "T-SMALL1",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // §6-6-4: keeps the turn on p0 after the end-of-turn effects resolve
        g.next_iid = 100;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &VBHOST, &PLAINHOST, &OTHER, &DNATGT, &SMALL])
    }

    // End of your turn: DNA the [VB] host + the other Digimon into the hand [VB] card, then the
    // rider lets the RESULT attack (it wins against the suspended 2000-DP opponent).
    #[test]
    fn end_of_turn_dna_then_result_attacks() {
        let reg = registry();
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["EX12-001", "T-VBHOST1"]));
        g.players[0].battle.push(inst(2, &["T-OTHER1"]));
        g.players[0].hand = vec!["T-DNATGT1".into()];
        g.players[0].deck = vec!["T-SMALL1".into(); 4]; // the §8-2-3 DNA draw
        let mut sus = inst(10, &["T-SMALL1"]);
        sus.suspended = true;
        g.players[1].battle.push(sus);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        // The one DNA window: [T-DNATGT1 (target), host top, T-OTHER1] — one grouped answer.
        let mut r = e.answer_choice(Answer::Indices(vec![0, 1, 2]));
        // The MayAttack rider: targets = [Player, Digimon(10)] → mode 2 = the suspended Digimon.
        assert_eq!(r, StepResult::AwaitDecision, "the rider offers an attack");
        r = e.answer_choice(Answer::Number(2));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        let result = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-DNATGT1"))
            .expect("the DNA result is on the field");
        assert!(
            result.stack().iter().any(|x| x == "EX12-001"),
            "Nyaromon rode into the merged stack"
        );
        assert!(
            result.stack().iter().any(|x| x == "T-OTHER1"),
            "the other source's card merged too"
        );
        assert!(result.suspended, "the rider attack suspended the result");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 8000-DP result won the rider battle"
        );
    }

    // The carrier has no [VB] trait → the inherited box never offers anything.
    #[test]
    fn non_vb_host_gets_no_offer() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-001", "T-PLAIN1"]));
        g.players[0].battle.push(inst(2, &["T-OTHER1"]));
        g.players[0].hand = vec!["T-DNATGT1".into()];
        g.players[0].deck = vec!["T-SMALL1".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::AdvancePhase),
            StepResult::Idle,
            "no [VB] carrier → no DNA gate"
        );
        let c = e.committed();
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(c.players[0].hand.iter().any(|x| x == "T-DNATGT1"));
    }

    // Declining the rider attack still leaves the DNA result standing (unsuspended).
    #[test]
    fn rider_attack_may_be_declined() {
        let reg = registry();
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["EX12-001", "T-VBHOST1"]));
        g.players[0].battle.push(inst(2, &["T-OTHER1"]));
        g.players[0].hand = vec!["T-DNATGT1".into()];
        g.players[0].deck = vec!["T-SMALL1".into(); 4];
        let mut sus = inst(10, &["T-SMALL1"]);
        sus.suspended = true;
        g.players[1].battle.push(sus);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert_eq!(
            e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind
            )),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Indices(vec![0, 1, 2]));
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Number(0)); // decline the rider attack
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let result = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-DNATGT1"))
            .expect("the DNA result is on the field");
        assert!(
            !result.suspended,
            "declined attack — the result stays active"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "nobody attacked the opponent"
        );
    }
}
