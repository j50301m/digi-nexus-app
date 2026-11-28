//! EX10-017 Mienumon（ミエーヌモン） — Digimon / Green·Purple / Lv.4 / DP 6000 / play 6 / Sup./Appmon /
//!   System / [Stealth]/[Leviathan].
//! Digivolve: Green·Purple Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//! [Effect]
//!   [Special Digivolution Condition] [App Fusion] [Mirrormon] & [Kabemon] & [Copipemon]: Cost 0
//!     (If 2 such cards are linked together, stack the link card on top and digivolve.)
//!   ＜Jamming＞ ＜Retaliation＞
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you
//!     may play 1 Tamer card with the [Leviathan] trait from your hand without paying the cost.
//! [Link DP] +3000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect]
//!   [All Turns] When any of your opponent's Digimon suspend, by trashing 1 of this Digimon's link
//!     cards, ＜Draw 1＞ and gain 1 memory.
//! Q&A:
//!   Q5048 — the [Link Effect] cost may be paid by trashing THIS card itself when it's the link.
//!   Q5049 — with multiple link cards, the cost may be paid with ANOTHER of the host's link cards.
//!   Q5394 — the 3-material App Fusion permits any ORDERED pair: {Mirrormon, Kabemon, Copipemon}
//!     choose-2 (6 combos: the FROM name digivolves, the other's link card is stacked on top).
//!
//! References: §15-7, §2-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_017::LINK_TRASH_GATE;
use crate::decision::prompt::catalog::ex10_017::PLAY_TAMER_GATE;

/// A [Leviathan]-trait Tamer card.
fn leviathan_tamer(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Tamer
        && crate::card_query::catalog::ex10_017::TRAIT_EXACT_1.matches(&def)
}

/// The controller's non-facedown battle-area Tamer count ("if you have 1 or fewer Tamers").
fn own_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// `[Your Turn][OPT]` `When::AnyLinked` (gate host == self, your turn, ≤1 own Tamer): you may
/// free-play a [Leviathan]-trait Tamer from hand.
fn when_linked_play_tamer(ctx: &ActivationCtx) -> RunResult {
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx
        .self_iid
        .clone()
        .filter(|host| members.iter().any(|m| m.host == *host))
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if host != me || ctx.game.turn() != ctx.controller || own_tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], leviathan_tamer, &PLAY_TAMER_GATE)
}

/// `[Link Effect] [All Turns]` `When::WhenSuspended` (host = the acting instance carrying this link
/// card): when an OPPONENT's Digimon suspends, by trashing 1 of the host's link cards, ＜Draw 1＞
/// and gain 1 memory.
static LINK_OPPONENT_SUSPENDED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members
            .iter()
            .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LINK_TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashLinks {
            host: CostPlacementHost::This,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![
                Op::Draw {
                    player: ctx.controller,
                    n: 1,
                },
                Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-017",
    name: "ミエーヌモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Official second ordinary circle: any color, Standard (並), cost 3.
        DigivolveReq {
            traits: &["並"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::STEALTH, crate::TypeTrait::LEVIATHAN],
    attribute: Attribute::System,
    form: Form::AppSuper,
    // Q5394: all 6 ordered pairs over {Mirrormon, Kabemon, Copipemon}.
    app_fusion: &[
        AppFusionReq {
            link_card: "カベモン",
            from_name: "ミラーモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "コピペモン",
            from_name: "ミラーモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ミラーモン",
            from_name: "カベモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "コピペモン",
            from_name: "カベモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ミラーモン",
            from_name: "コピペモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "カベモン",
            from_name: "コピペモン",
            cost: 0,
        },
    ],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    properties: &[Property::Jamming, Property::Retaliation],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you may play 1 Tamer card with the [Leviathan] trait from your hand without paying the cost.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、自分のテイマーが1体以下なら、自分の手札から、特徴に「リヴァイアサン」を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，若我方馴獸師在1隻以下，從我方手牌中，1張擁有「利維坦」特徵的馴獸師卡不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张拥有“利维坦”特征的驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your opponent's Digimon suspend, by trashing 1 of this Digimon's link cards, ＜Draw 1＞ and gain 1 memory.",
                "【お互いのターン】相手のデジモンがレストしたとき、このデジモンのリンクカード1枚を破棄することで、≪1ドロー≫し、メモリー+1。",
                "【雙方回合】對方的數碼寶貝休息時，廢除1張此數碼寶貝的連線卡片，《1抽》、記憶體+1。",
                "【双方的回合】当对方的数码宝贝转换为休息状态时，可丢弃此数码宝贝的1张链接卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_play_tamer(ctx),
            },
        ),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                stages: &LINK_OPPONENT_SUSPENDED_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static LEV_TAMER: CardDef = CardDef {
        number: "T-LEVT",
        name: "Leviathan Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LEVIATHAN],
        ..CardDef::EMPTY
    };
    // A plain Appmon link card that can plug into any host (unconditional ＜Link＞).
    static LINK2: CardDef = CardDef {
        number: "T-LINK2",
        name: "Link2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] suspends the opponent Digimon iid 10 (drives the link-suspend effect).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspendmon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 6, "Q5394: 6 ordered pairs");
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.from_name, r.link_card))
            .collect();
        for (a, b) in [
            ("ミラーモン", "カベモン"),
            ("ミラーモン", "コピペモン"),
            ("カベモン", "ミラーモン"),
            ("カベモン", "コピペモン"),
            ("コピペモン", "ミラーモン"),
            ("コピペモン", "カベモン"),
        ] {
            assert!(
                pairs.contains(&(a, b)),
                "missing App-fusion combo {a} & {b}"
            );
        }
        assert!(CARD.properties.contains(&Property::Jamming));
        assert!(CARD.properties.contains(&Property::Retaliation));
        assert_eq!(CARD.link_dp, 3000);
        assert_eq!(CARD.digivolve.len(), 3);
        for color in [Color::Green, Color::Purple] {
            assert!(
                CARD.digivolve.iter().any(|r| r.colors == [color]
                    && r.level == Some(3)
                    && r.cost == 3
                    && r.traits.is_empty()),
                "the first ordinary circle is green OR purple Lv.3 for 3"
            );
        }
        assert!(
            CARD.digivolve.iter().any(|r| r.colors.is_empty()
                && r.level.is_none()
                && r.cost == 3
                && r.traits == ["並"]),
            "official second circle is any-color Standard for 3"
        );
    }

    // [Your Turn][OPT] AnyLinked (host == self), ≤1 Tamer: when a link card is plugged into Mienumon
    // (the host), you may free-play a [Leviathan] Tamer from hand.
    #[test]
    fn getting_linked_plays_leviathan_tamer() {
        let reg = Registry::new(vec![&CARD, &LINK2, &LEV_TAMER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-017"], &[])); // Mienumon is the HOST
        g.players[0].hand = vec!["T-LINK2".into(), "T-LEVT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-LEVT")),
            "the [Leviathan] Tamer entered the field for free"
        );
    }

    // [Link Effect] [All Turns]: while Mienumon is a link card, an opponent Digimon suspending lets
    // the host trash 1 link → draw 1 + gain 1 memory.
    #[test]
    fn link_effect_on_opponent_suspend_draws_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP, &SUSPENDER]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST"], &["EX10-017"]));
        g.players[0].battle.push(inst(2, &["T-SUSP"], &[]));
        g.players[0].deck = vec!["T-OPP".into(), "T-OPP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        g.memory = 5; // below the §1-4-2 cap so the +1 gain is observable
        let hand_before = g.players[0].hand.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "opponent Digimon suspended (the trigger source)"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "＜Draw 1＞ resolved"
        );
        assert_eq!(c.memory, mem_before + 1, "gained 1 memory");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().is_empty()),
            "the link card was trashed as the cost"
        );
    }
}
