//! EX10-070 God Grade Unleashed（神グレード解放） — Option / Black / play cost 2 / [Appmon]·[Leviathan].
//! Number: EX10-070 · Name: God Grade Unleashed · Card Type: Option · Colour: Black · Cost: 2 ·
//!   Traits: [Appmon], [Leviathan].
//! [Effect]
//!   While you have a Digimon or Tamer with the [Appmon] trait on the field, you can ignore this
//!     card's color requirements.
//!   [Main] ＜Draw 1＞. Then, place this card in the battle area.
//!   [All Turns] When effects trash any of your Digimon's link cards, ＜Delay＞.
//!     ・You may link 1 Digimon card with the [Appmon] trait from your trash to 1 of those Digimon
//!       without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Place this card in the battle area.
//! Q&A: Q5184, Q5366, Q5367.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_070::DELAY_GATE;
use crate::decision::prompt::catalog::ex10_070::LINK_PICK;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::ex10_070::TRAIT_EXACT_1.matches(card)
}

/// An [Appmon]-trait Digimon card (the ＜Delay＞ link candidate; the ＜Link＞ gate is `link_condition_ok`).
fn appmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex10_070::TRAIT_EXACT_1.matches(&d)
}

/// `[Main]`: ＜Draw 1＞, then place this Option in the battle area.
fn main_draw_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// Q5367-shape gate: only an [Appmon] Digimon card carrying ＜Link＞ whose [Link Condition] accepts
/// `host` qualifies — "without paying the cost" waives the link COST only.
fn link_candidates(ctx: &Ctx, host: Iid) -> Vec<(usize, CardId)> {
    let p = ctx.controller;

    ctx.game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(appmon_digimon) && ctx.link_condition_ok(c, p, &host)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// effect[1] NEW-1 `[All Turns]` triggered ＜Delay＞ (`When::AnyLinkCardsTrashed`): when effects trash
/// any of your Digimon's link cards, trash this Option, then optionally free-link 1 [Appmon] Digimon
/// card from your trash to the host whose links were trashed ("those Digimon" = the event's host).
const DELAY_LINK_FROM_TRASH_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // "those Digimon" = the host whose links were trashed (the event payload). A board observer may
        // read `ctx.event`; the owner-scoped sweep already restricts delivery to the controller's board.
        let Event::LinkCardsTrashed { .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock: can't activate the turn this Option entered the battle area.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // "You may link 1 …": an optional gate; declining leaves the ＜Delay＞ unused (the Option stays —
        // the trash cost is only paid when the effect resolves). §15-7-5: whether a link candidate
        // exists is not part of the ＜Delay＞ cost, so it is read in the continuation
        // (`link_condition_ok` re-validates there; a host that already left yields no candidate).

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::LinkCardsTrashed { host, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            // §15-7-2 / §15-8-3-7: the trash is read, and chosen from, on the post-cost board.
            let cands = link_candidates(ctx, host.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(trash_idx, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &LINK_PICK)?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
                host,
                source: LinkCardSource::Trash(trash_idx),
                payment: Payment::WithoutPaying,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-070",
    name: "神グレード解放",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::APPMON, crate::TypeTrait::LEVIATHAN],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Draw 1＞. Then, place this card in the battle area.",
                "【メイン】≪1ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】《1抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】《抽1张卡》。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When effects trash any of your Digimon's link cards, ＜Delay＞.・You may link 1 Digimon card with the [Appmon] trait from your trash to 1 of those Digimon without paying the cost.",
                "【お互いのターン】自分のデジモンのリンクカードが効果で破棄されたとき、≪ディレイ≫。・自分のトラッシュから、特徴に「アプモン」を持つデジモンカード1枚をそのデジモン1体にコストを支払わずにリンクできる。",
                "【雙方回合】我方數碼寶貝的連線卡片因效果而被廢除時，《延遲》。・從我方廢卡區中，1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值即可與其中1隻數碼寶貝連線。",
                "【双方的回合】当我方数码宝贝的链接卡牌因效果被丢弃时，《延迟》。\n·可以从我方的废弃区中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与其中1只数码宝贝链接。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_place(ctx),
        }),
        Effect::staged(
            When::AnyLinkCardsTrashed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_LINK_FROM_TRASH_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Appmon] host (the field Appmon → color waiver + the link target).
    static APP_HOST: CardDef = CardDef {
        number: "T-AH",
        name: "AppHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // An [Appmon] Digimon card WITH a ＜Link＞ box (the trash link candidate).
    static APP_LINK: CardDef = CardDef {
        number: "T-AL",
        name: "AppLinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 2000,
        ..CardDef::EMPTY
    };
    // An [Appmon] Digimon card with NO ＜Link＞ box (Q5367-shape — never offered).
    static APP_NOLINK: CardDef = CardDef {
        number: "T-ANL",
        name: "AppNoLinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A plain Appmon link card already carried by the host (trashed to drive NEW-1).
    static LINK: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] trashes link-card index 0 off battle iid 1 (drives an effect trash).
    static LINK_TRASHER: CardDef = CardDef {
        number: "T-LTRASH",
        name: "LinkTrashermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashLinkAt {
                            iid: ctx.game.test_reference(1),
                            index: 0,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX10-070");
        assert_eq!(CARD.card_type, CardType::Option);
        assert_eq!(CARD.play_cost, 2);
        assert!(
            CARD.use_requirement.is_some(),
            "the [Appmon]-on-field colour waiver"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "アプモン"));
        assert_eq!(CARD.effects.len(), 3);
        // The [Security] place-in-battle box.
        assert!(
            CARD.effects
                .iter()
                .any(|e| matches!(e.when, When::Security))
        );
    }

    // [Main]: ＜Draw 1＞ then the Option lands in the battle area (waiver satisfied by an [Appmon] host).
    #[test]
    fn main_draws_then_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &APP_HOST, &LINK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, &["T-AH"])); // [Appmon] host → waiver + colour anyway
        g.players[0].hand = vec!["EX10-070".into()];
        g.players[0].deck = vec!["T-LINK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "＜Draw 1＞ (option left hand, drew 1)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-070")),
            "the Option landed in the battle area"
        );
    }

    // Trashing the host's link by effect allows ＜Delay＞ to link an [Appmon] with ＜Link＞ from trash (Q5367).
    #[test]
    fn new1_delay_links_appmon_from_trash_to_that_digimon() {
        let reg = Registry::new(vec![
            &CARD,
            &APP_HOST,
            &APP_LINK,
            &APP_NOLINK,
            &LINK,
            &LINK_TRASHER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // Host (iid 1) carrying a link card that will be trashed.
        let mut host = on_field(1, &["T-AH"]);
        *host.links_mut() = vec!["T-LINK".into()];
        g.players[0].battle.push(host);
        g.players[0].battle.push(on_field(2, &["T-LTRASH"])); // the trasher
        g.players[0]
            .battle
            .push(on_field(3, &["EX10-070"]).with_effect_placement()); // the placed Option (entered a prior turn)
        // Trash holds a ＜Link＞-less Appmon (not offered) + a ＜Link＞ Appmon (the link candidate).
        g.players[0].trash = vec!["T-ANL".into(), "T-AL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-AL".to_string()],
                        "Q5367: the ＜Link＞-less Appmon is not offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the ＜Delay＞ Option was trashed as the cost"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host survives");
        assert_eq!(
            host.links().len(),
            1,
            "the [Appmon] card was linked from the trash to the host"
        );
        assert!(
            host.links().iter().any(|l| l == "T-AL"),
            "the linked card is the ＜Link＞ Appmon, got {:?}",
            host.links()
        );
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-AL"),
            "the linked card left the trash"
        );
    }

    // §15-7-5: nothing linkable in the trash, yet the ＜Delay＞ gate is still offered — and paying it
    // really trashes the Option.
    #[test]
    fn the_delay_gate_is_offered_with_nothing_to_link() {
        let reg = Registry::new(vec![&CARD, &APP_HOST, &APP_NOLINK, &LINK, &LINK_TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        let mut host = on_field(1, &["T-AH"]);
        *host.links_mut() = vec!["T-LINK".into()];
        g.players[0].battle.push(host);
        g.players[0].battle.push(on_field(2, &["T-LTRASH"]));
        g.players[0]
            .battle
            .push(on_field(3, &["EX10-070"]).with_effect_placement());
        g.players[0].trash = vec!["T-ANL".into()]; // ＜Link＞-less: never a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if d.prompt.label.as_ref() == Some(&DELAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ gate is still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the ＜Delay＞ cost really was paid — the Option was trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().is_empty()),
            "nothing was linked — the ＜Link＞-less trash card was never a candidate"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // [Security]: the checked Option is placed in the battle area.
    #[test]
    fn security_places_option_in_battle() {
        let reg = Registry::new(vec![&CARD, &APP_HOST]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, &["T-AH"])); // attacker
        g.players[0].security = vec!["EX10-070".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-070")),
            "the Option placed in the battle area from security"
        );
    }
}
