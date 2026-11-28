//! BT13-055 Lamortmon（ラモールモン） — Green Digimon / Lv.5 / DP 8000 / play 8 / digivolve: Green Lv.4 cost 3.
//! Traits: Beast · Form Ultimate · Attribute Vaccine.
//! [Effect] [Hand][Main] If you have [Ruli Tsukiyono], by placing 1 [SymbareAngoramon] from your hand
//!   as 1 of your [Angoramon]'s bottom digivolution card, that Digimon digivolves into this card for a
//!   digivolution cost of 3, ignoring digivolution requirements.
//! [Inherited] [Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle,
//!   trash the top card of your opponent's security stack.
//! [Security] (none)
//! Q&A: Q2298 — the inherited "trash top of opp security" activates BEFORE the security check of the
//!   battle (here the inherited box fires on the §11 battle-win, then the §13 check proceeds).

use crate::card_query::catalog::bt13_055 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_055::HAND_MAIN_GATE;
use crate::decision::prompt::catalog::bt13_055::HOST_PICK;

fn is_ruli(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.matches_name(&query::NAME_EXACT_1)
}
fn is_angoramon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_name(&query::NAME_EXACT_ANGORAMON)
}
fn is_symbare(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_3.matches(&d)
}

/// "if you have [Ruli Tsukiyono]" — a [Ruli Tsukiyono] Tamer in play.
fn has_ruli(ctx: &Ctx) -> bool {
    ctx.game
        .battle(ctx.controller)
        .any(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| is_ruli(&d)))
}

/// The controller's [Angoramon] hosts.
fn angoramon_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| is_angoramon(&d)))
        .map(|i| i.iid())
        .collect()
}

/// The first hand index whose card is a [SymbareAngoramon], or `None`.
fn symbare_hand_idx(ctx: &Ctx) -> Option<usize> {
    ctx.game
        .own_hand()
        .iter()
        .position(|c| ctx.registry.get(c).is_some_and(is_symbare))
}

/// §15-8-4 condition: a [Ruli Tsukiyono] in play, a [SymbareAngoramon] in hand, an [Angoramon] in play.
fn can_activate(ctx: &Ctx) -> bool {
    has_ruli(ctx) && symbare_hand_idx(ctx).is_some() && !angoramon_hosts(ctx).is_empty()
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| has_ruli(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::Hand),
            accept: is_symbare,
            count: CostCardCount::Exact(1),
            pick: CostMixedCardPick::Together(&common::CARD_PLACEMENT_PICK),
            host: CostPlacementHost::Field {
                candidates: |ctx| angoramon_hosts(ctx),
                prompt: &HOST_PICK,
                auto_single: true,
            },
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(host) = input.paid().and_then(|p| p.placement_host(0)) else {
                return Ok(Outcome::Nothing);
            };
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                // "that Digimon digivolves into this card for a digivolution cost of 3, ignoring digivolution
                // requirements" — the A7 ignore-reqs fixed-cost stack.
                Op::EffectDigivolveFromHand {
                    controller: ctx.controller,
                    target: host,
                    hand_index,
                    payment: Payment::Specified(3),
                    requirements: crate::effect_evolution::catalog::bt13_055::IGNORE_ALL.mode(),
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                },
            ]))
        }),
    }),
};

fn inherited_win_trash_security(ctx: &Ctx) -> RunResult {
    // [Your Turn]: the inherited box is `[Your Turn]`; the §11 winner is self.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-055",
    name: "ラモールモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, trash the top card of your opponent's security stack.",
                "【自分のターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【我方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【我方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand][Main]",
                "[手札]【メイン】",
                "［手牌］【主要】",
                "[手牌]【主要】",
            )),
            text: PromptText::new(
                "[Hand][Main] If you have [Ruli Tsukiyono], by placing 1 [SymbareAngoramon] from your hand as 1 of your [Angoramon]’s bottom digivolution card, that Digimon digivolves into this card for a digivolution cost of 3, ignoring digivolution requirements.",
                "[手札]【メイン】自分の「月夜野瑠璃」がいるなら、自分の手札の「ジンバーアンゴラモン」1枚を自分の「アンゴラモン」1体の進化元の下に置くことで、そのデジモンをこのカードに進化条件を無視して進化コスト3で進化する。",
                "［手牌］【主要】若場上存在我方的「月夜野瑠璃」，將我方手牌中的1張「勁霸安哥拉獸」放置在我方1隻「安哥拉獸」的進化元下面，該數碼寶貝可無視此卡片的進化條件，以進化消耗值3進化。",
                "[手牌]【主要】若我方的场上存在“月夜野瑠璃”，则可将我方手牌中的1张“劲霸安哥拉兽”置于我方1只“安哥拉兽”的进化源最下方，并将该数码宝贝无视进化条件支付3费用进化成此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(can_activate)),
            stages: &HAND_MAIN_STAGES,
        }),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_win_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RULI: CardDef = CardDef {
        number: "T-RULI",
        name: "月夜野瑠璃",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ANGORAMON: CardDef = CardDef {
        number: "T-ANG",
        name: "アンゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SYMBARE: CardDef = CardDef {
        number: "T-SYM",
        name: "ジンバーアンゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A strong top placed over a buried Lamortmon so the buried inherited win-box fires.
    static STRONG: CardDef = CardDef {
        number: "T-STR",
        name: "Strongmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Hand][Main]: with Ruli + Angoramon in play and a hand SymbareAngoramon, place the Symbare under
    // the Angoramon and digivolve it into Lamortmon for cost 3 (ignoring reqs).
    #[test]
    fn hand_main_places_symbare_and_digivolves_into_lamortmon() {
        let reg = Registry::new(vec![&CARD, &RULI, &ANGORAMON, &SYMBARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ANG"], false)); // an [Angoramon] host
        g.players[0].battle.push(inst(2, &["T-RULI"], false)); // [Ruli Tsukiyono]
        // hand: SymbareAngoramon (idx 0, placed under) + Lamortmon (idx 1, the activating card).
        g.players[0].hand = vec!["T-SYM".into(), "BT13-055".into()];
        g.players[0].deck = vec!["T-ANG".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT13-055"),
            "Lamortmon stacked on the Angoramon"
        );
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-SYM"),
            "SymbareAngoramon placed as the BOTTOM dv-card"
        );
        assert!(
            host.stack().iter().any(|x| x == "T-ANG"),
            "the Angoramon is still in the stack"
        );
        assert_eq!(c.memory, 5, "paid the fixed digivolve cost 3 (8 → 5)");
    }

    // [Hand][Main] not legal without [Ruli Tsukiyono].
    #[test]
    fn hand_main_requires_ruli() {
        let reg = Registry::new(vec![&CARD, &ANGORAMON, &SYMBARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ANG"], false));
        g.players[0].hand = vec!["T-SYM".into(), "BT13-055".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateHandMain { hand_idx: 1, .. })),
            "no [Ruli Tsukiyono] → [Hand][Main] not legal"
        );
    }

    // Inherited [Your Turn][OPT]: winning a battle trashes the opponent's top security card.
    #[test]
    fn inherited_battle_win_trashes_opp_security() {
        let reg = Registry::new(vec![&CARD, &FOE, &STRONG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // Lamortmon buried under a strong 12000 top (its inherited [All-... -> Your Turn] box live).
        g.players[0]
            .battle
            .push(inst(1, &["BT13-055", "T-STR"], false));
        let mut foe = inst(10, &["T-FOE"], true); // suspended → legal attack target
        foe.suspended = true;
        g.players[1].battle.push(foe);
        g.players[1].security = vec![
            crate::SecCard::down("T-FOE".into()),
            crate::SecCard::down("T-FOE".into()),
        ];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon deleted in battle"
        );
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "1 opponent security trashed"
        );
    }

    // §15-7-4: declining the gate places nothing and digivolves nothing.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &RULI, &ANGORAMON, &SYMBARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ANG"], false));
        g.players[0].battle.push(inst(2, &["T-RULI"], false));
        g.players[0].hand = vec!["T-SYM".into(), "BT13-055".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the [Angoramon]"
        );
        assert_eq!(c.players[0].hand.len(), 2, "both hand cards stayed");
        assert_eq!(c.memory, 8, "no cost was paid");
    }
}
