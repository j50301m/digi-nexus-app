//! BT22-080 Eater (Human Form)（イーター（人型形態）） — Digimon / White / DP 6000 / play 6 / Eater / [CS]/[Eater].
//! Digivolve: [Eater (Species Form)]: Cost 2 (a special digivolution condition — name-scoped).
//! [Effect]
//!   [When Digivolving] You may place 1 [Eater (Species Form)] from this Digimon's digivolution cards
//!     as the bottom digivolution card of your [Mother Eater] in the breeding area.
//!   [Your Turn] [Once Per Turn] When this Digimon checks your opponent's security stack, you may play
//!     1 Tamer card with the [CS] trait from your hand without paying the cost.
//! [Inherited]
//!   {Breeding} [Your Turn] [Once Per Turn] When any of your Digimon cards with the [Eater] trait would
//!     be played, you may reduce the play costs by 1.
//! [Security] (none)
//! Q&A: Q4945 — the inherited reducer works per-copy (2 copies → each is its own [OPT]). Q4946 —
//!   [Security] effects take precedence over "when checks security"/"card removed" triggers; the turn
//!   player activates first. Q4947 — {Breeding} effects work only in the breeding area.

use crate::card_query::catalog::bt22_080 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_080::MOVE_SPECIES_PICK;

use crate::decision::prompt::catalog::bt22_080::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt22_080::REDUCE_GATE;

/// A hand Tamer card with the [CS] trait (the security-check play target).
fn cs_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && crate::card_query::catalog::bt22_080::TRAIT_EXACT_1.matches(&d)
}

/// inherited {Breeding}[Your Turn][OPT]: reduce a played [Eater]-trait Digimon's play cost by 1.
fn eater_play_reduce(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller
        || !own_play_matches(ctx, None, |d| {
            d.is_digimon_card() && crate::card_query::catalog::bt22_080::TRAIT_EXACT_2.matches(&d)
        })
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&REDUCE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(1)))
}

/// `[Your Turn][OPT]` when this Digimon checks the opponent's security: you may play 1 [CS] Tamer from
/// hand for free.
fn on_security_check(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], cs_tamer, &PLAY_TAMER_GATE)
}

use crate::decision::prompt::catalog::bt22_080::PLACE_SPECIES_GATE;

/// The iid of your [Mother Eater] in the breeding area (its egg is the top of its breeding stack).
fn breeding_mother_eater(ctx: &Ctx) -> Option<Iid> {
    ctx.game
        .breeding(ctx.controller)
        .find(|inst| {
            field_top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
        })
        .map(|inst| inst.iid())
}

/// `[When Digivolving]`: you MAY place 1 [Eater (Species Form)] from THIS Digimon's digivolution cards
/// as the BOTTOM digivolution card of your [Mother Eater] in the breeding area.
fn when_digivolving_place_under_mother_eater(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Must have an [Eater (Species Form)] among THIS Digimon's digivolution cards (below the top).
    let has_species = ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_EATER_SPECIES_FORM.matches(&d))
    });
    let Some(dest) = breeding_mother_eater(ctx) else {
        return Ok(Outcome::Nothing); // no breeding [Mother Eater] to place under
    };
    if !has_species {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&PLACE_SPECIES_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![
        Op::MoveNamedDigivolutionCardToHostBottom {
            from_host: me,
            name: "イーター（原種形態）".into(),
            to_host: dest,
            pick: MOVE_SPECIES_PICK.clone(),
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-080",
    name: "イーター（人型形態）",
    card_type: CardType::Digimon,
    form: Form::Eater,
    colors: &[Color::White],
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        name_exact: Some("イーター（原種形態）"),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may place 1 [Eater (Species Form)] from this Digimon's digivolution cards as the bottom digivolution card of your [Mother Eater] in the breeding area.",
                "【進化時】このデジモンの進化元から、「イーター（原種形態）」1枚を育成エリアの自分の「マザー・イーター」の進化元の下に置ける。",
                "【進化時】從此數碼寶貝的進化元中，可將1張「侵蝕者（原種型態）」放置在我方育成區「母體・侵蝕者」的進化元下面。",
                "【进化时】可以从此数码宝贝的进化源中，将1张“侵食者（原种型态）”置于我方养成区中的“侵食者母体”进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon checks your opponent's security stack, you may play 1 Tamer card with the [CS] trait from your hand without paying the cost.",
                "【自分のターン】[ターンに1回]このデジモンが相手のセキュリティをチェックしたとき、自分の手札から、特徴に「CS」を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］此數碼寶貝確認對方的安全區時，從我方手牌中，1張擁有「CS」特徵的馴獸師卡不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当此数码宝贝判定对方的安防卡牌时，可以从我方的手牌中，不支付费用登场1张拥有“CS”特征的驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "{Breeding} [Your Turn] [Once Per Turn]",
                "{育成}【自分のターン】[ターンに1回]",
                "｛育成｝【我方回合】［每回合1次］",
                "{养成}【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "{Breeding} [Your Turn] [Once Per Turn] When any of your Digimon cards with the [Eater] trait would be played, you may reduce the play costs by 1.",
                "{育成}【自分のターン】[ターンに1回]特徴に「イーター」を持つデジモンカードが登場するとき、支払う登場コスト-1できる。",
                "｛育成｝【我方回合】［每回合1次］擁有「侵蝕者」特徵的數碼寶貝卡登場時，可以耗費登場消耗值-1。",
                "{养成}【我方的回合】[每回合1次]当拥有“侵食者”特征的数码宝贝卡牌将要登场时，可以使需支付的登场费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_place_under_mother_eater(ctx),
            },
        ),
        Effect::new(
            When::SecurityChecked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_check(ctx),
            },
        ),
        Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Breeding,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| eater_play_reduce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS_TAMER: CardDef = CardDef {
        number: "T-CST",
        name: "CS Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The special digivolution condition is name-scoped to [Eater (Species Form)].
    #[test]
    fn digivolve_line_names_eater_species_form() {
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].name_exact, Some("イーター（原種形態）"));
        assert_eq!(CARD.digivolve[0].cost, 2);
    }

    // A do-nothing Option, so the security card checked below neither battles nor triggers.
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    // [Your Turn][OPT] on a security check: opt in → the hand [CS] Tamer reaches the board free.
    #[test]
    fn security_check_plays_cs_tamer_free() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-080"]));
        g.players[0].hand = vec!["T-CST".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CST")),
            "the [CS] Tamer entered play"
        );
        assert!(c.players[0].hand.is_empty());
        assert_eq!(c.memory, 3, "played without paying its cost 3");
    }

    // No [CS] Tamer in hand → the security-check clause asks nothing at all (empty script).
    #[test]
    fn security_check_no_tamer_is_no_op() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-080"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert!(e.committed().players[1].security.is_empty());
    }

    static MOTHER: CardDef = CardDef {
        number: "T-ME",
        name: "マザー・イーター",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        play_cost: CardNumber::new(20),
        traits: &[crate::TypeTrait::CS],
        form: Form::Eater,
        ..CardDef::EMPTY
    };
    static SPECIES: CardDef = CardDef {
        number: "T-SPECIES",
        name: "イーター（原種形態）",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        form: Form::Eater,
        ..CardDef::EMPTY
    };

    /// Digivolve BT22-080 onto the battle [Eater (Species Form)] (iid 1), with `breeding_mother`
    /// deciding whether a breeding [Mother Eater] (iid 9) exists to receive the Species card.
    fn digivolve_onto_species(breeding_mother: bool, script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SPECIES]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SPECIES"]));
        if breeding_mother {
            g.players[0].breeding.push(inst(9, &["T-ME"]));
        }
        g.players[0].hand = vec!["BT22-080".into()];
        g.players[0].deck = vec!["T-SPECIES".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            script,
        );
        e.committed().clone()
    }

    // [When Digivolving]: the [Eater (Species Form)] leaves this Digimon's stack and lands as the
    // BOTTOM digivolution card of the breeding [Mother Eater].
    #[test]
    fn when_digivolving_moves_species_under_breeding_mother_eater() {
        let c = digivolve_onto_species(true, &[Answer::Bool(true)]);
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved host");
        assert_eq!(
            host.stack(),
            vec!["BT22-080".to_string()],
            "the Species card left this Digimon's digivolution cards"
        );
        let egg = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 9)
            .expect("the breeding [Mother Eater]");
        assert_eq!(
            egg.stack(),
            vec!["T-SPECIES".to_string(), "T-ME".to_string()],
            "§4-4-2: placed as the BOTTOM digivolution card, under the egg"
        );
    }

    // No breeding [Mother Eater] → no destination, so nothing is even asked.
    #[test]
    fn when_digivolving_no_breeding_mother_eater_is_no_op() {
        let c = digivolve_onto_species(false, &[]);
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved host");
        assert_eq!(
            host.stack(),
            vec!["T-SPECIES".to_string(), "BT22-080".to_string()],
            "the Species card stayed put"
        );
    }

    // Inherited {Breeding}[Your Turn][OPT]: a played [Eater]-trait Digimon costs 1 less.
    #[test]
    fn breeding_inherited_reduces_eater_play_cost() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SPECIES]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // BT22-080 as a digivolution card of the breeding stack — the only place this box is live.
        g.players[0]
            .breeding
            .push(inst(9, &["T-ME", "BT22-080", "T-SPECIES"]));
        g.players[0].hand = vec!["T-SPECIES".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)],
        );
        assert_eq!(
            e.committed().memory,
            5 - (3 - 1),
            "the [Eater] Digimon's play cost 3 was reduced by 1"
        );
    }

    // A SECOND [Eater (Species Form)] printing — so a test can tell which one moved.
    static SPECIES2: CardDef = CardDef {
        number: "T-SPECIES2",
        name: "イーター（原種形態）",
        card_type: CardType::Digimon,
        form: Form::Eater,
        colors: &[Color::White],
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };

    // §15-10 / §15-11-1: with TWO [Eater (Species Form)] digivolution cards, WHICH one is placed
    // under the breeding [Mother Eater] is the player's choice. Slot 0 is a non-qualifying filler,
    // so the second candidate is the THIRD slot — an answer read as a slot index moves the wrong
    // card.
    #[test]
    fn the_player_chooses_which_species_card_moves() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SPECIES, &SPECIES2, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-SPECIES", "T-SPECIES2"]));
        g.players[0].breeding.push(inst(9, &["T-ME"]));
        g.players[0].hand = vec!["BT22-080".into()];
        g.players[0].deck = vec!["T-SPECIES".into()];
        let mut e = Engine::new(g, &reg);
        let mut candidates: Vec<CardId> = Vec::new();
        let mut label: Option<PromptText> = None;
        act_scripted_with(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(true), Answer::Indices(vec![1])],
            |d| {
                if let DecisionKind::ChooseCards { options, .. } = &d.kind {
                    candidates = options.clone();
                    label = d.prompt.label.clone();
                }
            },
        );
        assert_eq!(
            label,
            Some(MOVE_SPECIES_PICK.text().clone()),
            "the window names the card it is asking about"
        );
        assert_eq!(
            candidates,
            vec!["T-SPECIES".to_string(), "T-SPECIES2".to_string()],
            "both [Eater (Species Form)] digivolution cards were offered"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .breeding
                .iter()
                .find(|i| i.iid == 9)
                .map(|i| i.stack()),
            Some(vec!["T-SPECIES2".to_string(), "T-ME".to_string()]),
            "the card the player chose went under the breeding [Mother Eater]"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stack().contains(&"T-SPECIES".to_string())),
            "the candidate the player did NOT choose stayed under this Digimon"
        );
    }
}
