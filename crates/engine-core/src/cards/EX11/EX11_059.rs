//! EX11-059 Reina Oumi（近江 黎七） — Tamer / Yellow·Purple / play cost 4 / [NSo]/[LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] [On Play] By trashing 1 [NSo] trait card from your hand, ＜Draw 1＞
//!     and gain 1 memory.
//!   [All Turns] When any of your [NSo] trait Digimon are deleted, by suspending this Tamer, 1 of
//!     your [NSo] trait Digimon and 1 [NSo] trait Digimon card in the trash may DNA digivolve into a
//!     Digimon card with the [NSo] trait in the hand.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q5913, §15-7, §15-7-2, §15-7-4.

use crate::card_query::catalog::ex11_059 as query;
use crate::cards::prelude::*;

/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex11_059::GROUP_NSO_DIGIMON;
use crate::decision::prompt::catalog::ex11_059::GROUP_NSO_TRASH_CARD;

use crate::decision::prompt::catalog::ex11_059::DNA_GATE;
use crate::decision::prompt::catalog::ex11_059::DNA_SET_PROMPT;
use crate::decision::prompt::catalog::ex11_059::TRASH_GATE;
use crate::decision::prompt::catalog::ex11_059::TRASH_PICK;

/// "[NSo] trait" — exact trait match (a printed archetype token, not a substring word).
fn has_nso(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex11_059::PRINTED_1.matches(&d)
}

/// "1 [NSo] trait Digimon card" — an [NSo] card that is a Digimon (the DNA source / target).
fn nso_digimon_card(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && has_nso(d)
}

/// effect[0]/[1] `[Start of Your Main Phase]`/`[On Play]`: by trashing 1 [NSo] hand card, ＜Draw 1＞
/// and gain 1 memory.
static TRASH_NSO_DRAW_MEMORY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        !matches!(ctx.event.clone(), Event::PhaseStarted(_)) || ctx.game.turn() == ctx.controller
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, d| has_nso(&d),
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;
            {
                Ok(Outcome::Sequence(vec![
                    Op::Draw { player: p, n: 1 },
                    Op::GainMemory {
                        player: p,
                        delta: 1,
                    },
                ]))
            }
        }),
    }),
};

/// effect[2] `[All Turns]`: when any of your [NSo] Digimon are deleted, by suspending this Tamer,
/// optionally DNA digivolve a field [NSo] + a trash [NSo] into an [NSo] hand card.
const ON_NSO_DELETED_DNA_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.facts
                    .as_ref()
                    .is_some_and(|f| f.is_digimon && f.matches_trait(&query::PRINTED_1))
        }) {
            return false;
        }

        // §15-7-2: the suspend cost must be payable. §15-7-5: whether the three DNA pieces (a field
        // [NSo], a trash [NSo], an [NSo] hand target) exist is the benefit's business, read after it.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // "may" → labeled yes/no gate first (the whole rider, incl. the suspend cost, is optional).

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DNA_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let me_player = ctx.controller;

            // §15-7-2 / §15-8-3-7: the whole DNA window — hand target, field source and trash
            // source — is built, and chosen from, on the post-cost board.
            // ONE window: the [NSo] hand target + the battle [NSo] (left slot) + the trash [NSo]
            // (right slot, a zone material). Candidates are trait-filtered here, so the window never
            // offers a non-[NSo] card.
            let field_iids: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| has_nso(&d))
                })
                .collect();
            let into_cands: Vec<(usize, CardId)> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| nso_digimon_card(&d)))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            let trash_cands: Vec<DnaSourceCand> = ctx
                .game
                .trash(me_player)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| nso_digimon_card(&d)))
                .map(|(i, c)| DnaSourceCand::Zone {
                    zone: CardZone::Trash,
                    index: i,
                    card: c.clone(),
                })
                .collect();
            if field_iids.is_empty() || into_cands.is_empty() || trash_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(choice) = ctx.pick_dna_set_prompt(
                DnaTargetSlot {
                    zone: CardZone::Hand,
                    candidates: into_cands.clone(),
                },
                DnaSourceSlots::Slots {
                    slots: [
                        field_iids.into_iter().map(DnaSourceCand::Field).collect(),
                        trash_cands,
                    ],
                    headings: [GROUP_NSO_DIGIMON.clone(), GROUP_NSO_TRASH_CARD.clone()],
                },
                None,
                &DNA_SET_PROMPT,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            let [
                DnaPickedSource::Field(field),
                DnaPickedSource::Zone {
                    zone: CardZone::Trash,
                    index: trash_idx,
                },
            ] = choice.sources
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(_) = into_cands.iter().find(|(i, _)| *i == choice.target_idx) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::DnaDigivolveMixedZone {
                hand_index: choice.target_idx,
                sources: [DnaSource::Field(field), DnaSource::Trash(trash_idx)],
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-059",
    name: "近江 黎七",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow, Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::NSO, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] By trashing 1 [NSo] trait card from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】【登場時】自分の手札から、特徴に「NSo」を持つカード1枚を破棄することで、≪1ドロー≫し、メモリー+1。",
                "【我方主要階段開始時】【登場時】從我方手牌中，廢除1張擁「NSo」特徵的卡片，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】【登场时】可从我方的手牌中，丢弃1张拥有“NSo”特征的卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [NSo] trait Digimon are deleted, by suspending this Tamer, 1 of your [NSo] trait Digimon and 1 [NSo] trait Digimon card in the trash may DNA digivolve into a Digimon card with the [NSo] trait in the hand.",
                "【お互いのターン】特徴に「NSo」を持つ自分のデジモンが消滅したとき、このテイマーをレストさせることで、特徴に「NSo」を持つ自分のデジモン1体とトラッシュの特徴に「NSo」を持つデジモンカード1枚で手札の特徴に「NSo」を持つデジモンカードにジョグレス進化できる。",
                "【雙方回合】我方擁有「NSo」特徵的數碼寶貝消滅時，使此馴獸師休息，可將我方1隻擁有「NSo」特徵的數碼寶貝和1張廢卡區中擁有「NSo」特徵的數碼寶貝卡合體進化成手牌中擁有「NSo」特徵的數碼寶貝卡。",
                "【双方的回合】当我方拥有“NSo”特征的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并可以将我方1只拥有“NSo”特征的数码宝贝和废弃区中1张拥有“NSo”特征的数码宝贝卡牌合步进化成手牌中拥有“NSo”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_NSO_DRAW_MEMORY_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_NSO_DRAW_MEMORY_STAGES,
            },
        ),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_NSO_DELETED_DNA_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn deleted_facts(
        game: &Game,
        registry: &Registry,
        owner: Pid,
        iid: crate::Iid,
        top: &str,
    ) -> Option<crate::state::CardAtEvent> {
        let mut before = game.clone();
        for player in &mut before.players {
            player.battle.retain(|i| i.iid != iid);
        }
        before.players[owner]
            .battle
            .push(Instance::new(iid, vec![top.into()]));
        Some(
            crate::state::CardAtEvent::capture(&before, registry, iid).expect("deleted card facts"),
        )
    }

    // An [NSo] Digimon (a DNA field source, a deletion subject, and — as a lower level — the DNA
    // sources' base).
    static NSO_LOW: CardDef = CardDef {
        number: "T-NSOL",
        name: "NsoLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // An [NSo] Lv.6 DNA target with a DNA requirement matching two Lv.4/Lv.5 [NSo] sources.
    static NSO_DNA: CardDef = CardDef {
        number: "T-NSODNA",
        name: "NsoMegamon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::NSO],
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static NSO_PURPLE: CardDef = CardDef {
        number: "T-NSOP",
        name: "NsoPurplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // An [NSo] Lv.5 — deleting THIS puts an [NSo] card in the trash that no DNA slot accepts, so
    // the DNA window's candidate list stays the one the assertions name.
    static NSO_HIGH: CardDef = CardDef {
        number: "T-NSOH",
        name: "NsoHighmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // A Tamer whose [Main] deletes iid 5 — the ally [NSo] deletion that fires effect[2].
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(5),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [Start of Your Main Phase] (effect index 0): the same trash-cost body on the phase hook.
    #[test]
    fn start_of_main_trashes_nso_draws_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &NSO_LOW, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing out of Breeding opens Main
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-059"], false));
        g.players[0].hand = vec!["T-NSOL".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-NSOL".to_string()],
            "the [NSo] hand card paid the cost"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-PLAIN".to_string()],
            "＜Draw 1＞ replaced it"
        );
        assert_eq!(c.memory, 4, "…and gained 1 memory");
        assert_eq!(c.phase, Phase::Main);
    }

    #[test]
    fn hand_cost_only_offers_nso_cards_and_trashes_the_chosen_copy() {
        let reg = Registry::new(vec![&CARD, &NSO_LOW, &NSO_PURPLE, &PLAIN]);
        let mut g = Game::new();
        g.phase = Phase::Breeding;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX11-059"], false));
        g.players[0].hand = vec!["T-PLAIN".into(), "T-NSOL".into(), "T-NSOP".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);

        let DecisionKind::ChooseCards {
            options, min, max, ..
        } = e.decision().expect("hand cost").kind.selection_kind()
        else {
            panic!("expected card choice")
        };
        assert_eq!(options, &["T-NSOL", "T-NSOP"]);
        assert_eq!((*min, *max), (1, 1));
        e.answer_choice(Answer::Indices(vec![1]));
        assert!(e.decision().is_none());
        assert_eq!(e.committed().players[0].trash, ["T-NSOP"]);
        assert_eq!(
            e.committed().players[0].hand,
            ["T-PLAIN", "T-NSOL", "T-PLAIN"]
        );
        assert_eq!(e.committed().memory, 4);
    }

    // [All Turns] (effect index 2) end-to-end: an ally [NSo] Digimon really dies, Reina really
    // suspends, and the DNA digivolution really lands on the board.
    #[test]
    fn nso_deletion_end_to_end_dna_digivolves() {
        let reg = Registry::new(vec![
            &CARD,
            &NSO_LOW,
            &NSO_PURPLE,
            &NSO_DNA,
            &NSO_HIGH,
            &KILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-059"], false)); // Reina, unsuspended
        g.players[0].battle.push(inst(2, &["T-NSOL"], false)); // the field DNA source
        g.players[0].battle.push(inst(3, &["T-KILL"], false));
        g.players[0].battle.push(inst(5, &["T-NSOH"], false)); // the ally that dies
        g.players[0].trash = vec!["T-NSOP".into()]; // the trash DNA source
        g.players[0].hand = vec!["T-NSODNA".into()]; // the DNA target
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 3 },
            &[
                Answer::Bool(true),             // the DNA activation gate
                Answer::Indices(vec![0, 1, 2]), // target + field source + trash source
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the ally [NSo] Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Reina suspended as the cost"
        );
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-NSODNA"))
            .expect("the DNA target reached the battle area");
        assert!(
            dna.stack().contains(&"T-NSOL".to_string())
                && dna.stack().contains(&"T-NSOP".to_string()),
            "both the field and the trash [NSo] became its digivolution cards, got {:?}",
            dna.stack()
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the field source was consumed"
        );
    }

    // [On Play]: trash an [NSo] hand card → Draw 1 + gain 1 memory.
    #[test]
    fn on_play_trashes_nso_draws_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &NSO_LOW, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX11-059".into(), "T-NSOL".into()]; // Reina + an [NSo] card to trash
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the [NSo] card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-NSOL"),
            "the [NSo] hand card was trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-OPP"),
            "drew a card"
        );
    }

    // [On Play] with NO [NSo] hand card → the cost is unpayable → no trash/draw.
    #[test]
    fn on_play_no_nso_card_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX11-059".into(), "T-PLAIN".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(
            r,
            StepResult::Idle,
            "no [NSo] hand card → no prompt, resolves"
        );
        assert!(
            !e.committed().players[0]
                .trash
                .iter()
                .any(|t| t == "T-PLAIN"),
            "nothing trashed"
        );
    }

    // [All Turns]: an [NSo] Digimon of yours is deleted → suspend Reina → DNA digivolve a field [NSo]
    // + a trash [NSo] into an [NSo] hand card. Direct-body test (synthesised Deleted event).
    #[test]
    fn nso_deletion_dna_digivolves_from_field_and_trash() {
        let reg = Registry::new(vec![&CARD, &NSO_LOW, &NSO_PURPLE, &NSO_DNA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-059"], false)); // Reina (unsuspended)
        g.players[0].battle.push(inst(2, &["T-NSOL"], false)); // a your [NSo] Yellow Lv.4 field source
        g.players[0].trash = vec!["T-NSOP".into()]; // a [NSo] Purple Lv.4 trash source
        g.players[0].hand = vec!["T-NSODNA".into()]; // the [NSo] DNA target
        // Answers: yes-gate, then the one DNA window — options [T-NSODNA (target),
        // T-NSOL (field), T-NSOP (trash)].
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0, 1, 2]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-059".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 9,
                    top: "T-NSOL".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 0, 9, "T-NSOL"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[2].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "suspends Reina, got {ops:?}"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::DnaDigivolveMixedZone {
                            sources: [
                                crate::DnaSourceData::Field(2),
                                crate::DnaSourceData::Trash(0)
                            ],
                            ..
                        }
                    )),
                    "DNA digivolves the field [NSo] + trash [NSo], got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // §15-7-5 (裁決 99): the three DNA pieces are the BENEFIT, so an empty trash and hand do not
    // close the gate — the suspend is still offered and still paid.
    #[test]
    fn the_dna_gate_is_offered_with_no_dna_pieces() {
        let reg = Registry::new(vec![&CARD, &NSO_LOW, &NSO_PURPLE, &NSO_DNA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-059"], false)); // Reina (unsuspended)
        // No field [NSo], no trash [NSo], no [NSo] hand target — nothing to DNA digivolve with.
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-059".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 9,
                    top: "T-NSOL".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 0, 9, "T-NSOL"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = flatten_paid(&ctx, CARD.effects[2].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
            "the suspend cost is still paid, got {ops:?}"
        );
        assert!(
            !ops.iter()
                .any(|o| matches!(o, crate::OpData::DnaDigivolveMixedZone { .. })),
            "…and no DNA digivolution happened, got {ops:?}"
        );
    }

    // §15-7-4: the trash cost opens with a labeled gate, and declining it costs nothing.
    #[test]
    fn declining_the_trash_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &NSO_LOW, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX11-059".into(), "T-NSOL".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&TRASH_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the trash cost was offered as a labeled gate");
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-NSOL".to_string()],
            "declined — the [NSo] card stayed in hand and nothing was drawn"
        );
        assert_eq!(
            c.memory,
            5 - 4,
            "declined — only the play cost moved memory"
        );
    }

    // REVERT-PROOF: a NON-[NSo] Digimon's deletion does NOT fire the box.
    #[test]
    fn non_nso_deletion_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &NSO_LOW, &NSO_PURPLE, &NSO_DNA]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-059"], false));
        g.players[0].battle.push(inst(2, &["T-NSOL"], false));
        g.players[0].trash = vec!["T-NSOP".into()];
        g.players[0].hand = vec!["T-NSODNA".into()];
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-059".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 9,
                    top: "T-PLAIN".into(), // a NON-[NSo] deletion
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 0, 9, "T-PLAIN"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[2].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a non-[NSo] deletion never fires the DNA rider"
        );
    }

    // [Security]: a checked Reina is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-OPP"], false));
        g.players[0].security = vec!["EX11-059".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-059")),
            "the Tamer played from security for free"
        );
    }
}
