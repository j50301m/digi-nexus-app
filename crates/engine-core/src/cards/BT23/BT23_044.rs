//! BT23-044 Lilamon（ライラモン） — Digimon / Green / Lv.5 / DP 7000 / play 7 / Ultimate / Data / [Fairy]/[CS].
//! Digivolve: Green Lv.4: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait:
//!   Cost 3.
//! [Effect]
//!   When this card would be played from the hand, if you have [Yuuko Kamishiro] or a [CS] trait
//!     Digimon, reduce the play cost by 3.
//!   [On Play] [When Digivolving] By suspending 1 Digimon, until your opponent's turn ends, their
//!     effects can't return 1 of your Digimon with [Vegetation], [Plant] or [Fairy] in any of its
//!     traits or the [CS] trait to hands or decks.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash
//!     their top security card.
//! [Security] (none)
//! Q&A: Q5305 — the suspend cost may target EITHER player's Digimon. Q5306 — the inherited box does
//!   NOT activate when this Digimon and the opponent's Digimon are deleted at the same time.
//!
//! References: §15-7, §7-1.

use crate::card_query::catalog::bt23_044 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_044::PROTECT_PICK;
use crate::decision::prompt::catalog::bt23_044::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt23_044::SUSPEND_PICK;

/// 「特徴に「植物型」/「妖精型」を含むか特徴に「CS」を持つ自分のデジモン」 — the fragment read for
/// the 含む clauses, the exact read for [CS].
fn protectable(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.matches_trait(&query::TRAIT_CONTAINS_VEGETATION)
            || d.matches_trait(&query::TRAIT_CONTAINS_FAIRY)
            || d.matches_trait(&query::PRINTED_1))
}

/// `When::WouldBePlayed`: −3 while you have [Yuuko Kamishiro] or a [CS] trait Digimon.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != CARD.number {
        return Ok(Outcome::Nothing);
    }
    // "[Yuuko Kamishiro]" — a battle-area card named it (name-override aware via ctx.name_is).
    let has_yuuko = ctx
        .game
        .battle(ctx.controller)
        .any(|i| ctx.matches_name(&i.iid(), &query::NAME_EXACT_YUUKO_KAMISHIRO));
    let has_cs_digimon = !ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::bt23_044::PRINTED_1),
        )
        .is_empty();
    if !has_yuuko && !has_cs_digimon {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(3)))
}

/// The controller's [Vegetation]/[Plant]/[Fairy]-in-traits or [CS]-trait Digimon.
fn protect_targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| protectable(&d)))
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: by suspending 1 Digimon (either side, Q5305), grant the N7
/// opponent-scoped return immunity to 1 of your protectable Digimon until their turn ends.
const SUSPEND_THEN_PROTECT_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SUSPEND_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            // The §15-7 cost: 1 UNSUSPENDED Digimon of either side.
            let cost_cands = ctx.all_digimons(Filter::any_digimon().suspended(false));
            // The protect pool is read in the continuation (§15-7-5). It is never empty anyway: this
            // Digimon is itself [Fairy]/[CS], and the box only runs while it is the top card.
            if cost_cands.is_empty() {
                return Vec::new(); // "by X" — unpayable / declined
            }
            cost_cands
        },
        prompt: &SUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
        let targets = protect_targets(ctx);
        if targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(protected) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &PROTECT_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::GrantImmunity {
            targets: vec![protected],
            immunity: Immunity::ReturnByOpponentEffects,
            duration: until_their_turn_end(ctx),
        }]))
    }),
});

/// Inherited `[All Turns][OPT]` `When::WhenWinningBattle` (surviving winner only, Q5306): trash the
/// opponent's top security card.
fn inherited_win_trash_security(ctx: &Ctx) -> RunResult {
    let Event::WonBattle { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-044",
    name: "ライラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By suspending 1 Digimon, until your opponent's turn ends, their effects can't return 1 of your Digimon with [Vegetation], [Plant] or [Fairy] in any of its traits or the [CS] trait to hands or decks.",
                "【登場時】【進化時】デジモン1体をレストさせることで、相手のターン終了まで、特徴に「植物型」/「妖精型」を含むか特徴に「CS」を持つ自分のデジモン1体は相手の効果で手札/デッキに戻らない。",
                "【登場時】【進化時】使1隻數碼寶貝休息，在對方回合結束前，我方1隻含有「植物型」/「妖精型」特徵或擁有「CS」特徵的數碼寶貝不會因對方的效果而放回手牌/卡組。",
                "【登场时】【进化时】可将1只数码宝贝转换为休息状态，直到对方的回合结束为止，我方1只特征中包含“植物型”/“妖精型”或拥有“CS”特征的数码宝贝不会因对方的效果而放回到手牌/卡组。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played from the hand, if you have [Yuuko Kamishiro] or a [CS] trait Digimon, reduce the play cost by 3.",
                "このカードが手札から登場するとき、自分の「神代悠子」か特徴に「CS」を持つ自分のデジモンがいるなら、支払う登場コスト-3。",
                "這張卡片從手牌中登場時，若場上存在我方的「神代悠子」或擁有「CS」特徵的數碼寶貝，耗費登場消耗值-3。",
                "当此卡牌将要从手牌中登场时，若我方场上存在“神代悠子”或拥有“CS”特征的数码宝贝，则需支付的登场费用-3。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &SUSPEND_THEN_PROTECT_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &SUSPEND_THEN_PROTECT_STAGES,
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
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

    // A [CS] Digimon (arms the play-cost cut and is a protectable target).
    static CSD: CardDef = CardDef {
        number: "T-CSD",
        name: "Csmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static FAIRY: CardDef = CardDef {
        number: "T-FAI",
        name: "Fairymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::FAIRY],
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
    // A weaker suspended defender (the attacker wins and survives).
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An attacker top that carries the buried Lilamon (DP 5000).
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Top5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // An equal-DP suspended defender (mutual deletion — Q5306).
    static EQ: CardDef = CardDef {
        number: "T-EQ",
        name: "Eqmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // WouldBePlayed: with a [CS] Digimon on the board the hand play costs 7 − 3 = 4. The on-play
    // suspend-cost then protects the [Fairy] Digimon with the N7 opponent-scoped return immunity.
    #[test]
    fn discounted_play_then_protects_fairy() {
        let reg = Registry::new(vec![&CARD, &CSD, &FAIRY, &FOE]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-FAI"]));
        g.players[0].battle.push(inst(2, &["T-CSD"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[0].hand = vec!["BT23-044".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut suspend_done = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if !suspend_done => {
                    // Q5305: EITHER side may pay — the opponent's Digimon must be offered.
                    assert!(
                        options.contains(&10),
                        "the opponent's Digimon is a legal cost (Q5305)"
                    );
                    suspend_done = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 6, "7 − 3 = 4 paid (10 → 6)");
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "the [Fairy] Digimon carries the N7 opponent-scoped return immunity"
        );
    }

    // No [Yuuko Kamishiro] and no [CS] Digimon → the full cost 7 is paid.
    #[test]
    fn no_gate_no_discount() {
        let reg = Registry::new(vec![&CARD, &FAIRY]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-FAI"])); // [Fairy] but NOT [CS]
        g.players[0].hand = vec!["BT23-044".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the on-play gate
        }
        let c = e.committed();
        assert_eq!(c.memory, 3, "full cost 7 paid (10 → 3)");
    }

    // [When Digivolving]: the identical suspend+protect body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_suspends_and_protects() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &FAIRY, &FOE]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].battle.push(inst(2, &["T-FAI"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[0].hand = vec!["BT23-044".into()];
        g.players[0].deck = vec!["T-FOE".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i
                    .buffs()
                    .iter()
                    .any(|b| b.kind == BuffKind::Immune(Immunity::ReturnByOpponentEffects))),
            "the [Fairy] Digimon carries the N7 opponent-scoped return immunity"
        );
    }

    // Inherited [All Turns][OPT]: winning the battle (survivor) trashes the opponent's top security.
    #[test]
    fn inherited_win_trashes_opponent_security() {
        let reg = Registry::new(vec![&CARD, &TOP5, &WEAK, &FOE]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-044", "T-TOP5"])); // Lilamon buried
        let mut defender = inst(10, &["T-WEAK"]);
        defender.suspended = true; // §11-2-7: only a suspended Digimon is attackable
        g.players[1].battle.push(defender);
        g.players[1].security = vec![
            SecCard::down(("T-FOE".to_string()).into()),
            SecCard::down(("T-FOE".to_string()).into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the defender was deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "their top security card was trashed"
        );
    }

    // Q5306: a mutual deletion (equal DP) does NOT activate the inherited box.
    #[test]
    fn mutual_deletion_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &TOP5, &EQ, &FOE]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-044", "T-TOP5"]));
        let mut defender = inst(10, &["T-EQ"]); // DP 5000 == the attacker's 5000
        defender.suspended = true;
        g.players[1].battle.push(defender);
        g.players[1].security = vec![
            SecCard::down(("T-FOE".to_string()).into()),
            SecCard::down(("T-FOE".to_string()).into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker also died"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "no security trashed — Q5306"
        );
    }
}
