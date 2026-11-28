//! EX9-035 Palmon（パルモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, Vegetation/DM/Ver.4, Data.
//! Digivolve: Green cost 0 from Lv.2.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[DM] trait: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with the [DM] trait to
//!         the hand and place 1 card with the [Ver.4] trait face down as the bottom digivolution card of
//!         any of your Digimon with the [DM] trait. Return the rest to the bottom of the deck.
//! Inherited: [When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon.
//! Security: (none)
//!
//! - effect[0] `[On Play]` = the shared M3 `common::reveal_add_dm_place_verx(ctx, "Ver.4")` (Q4787: add
//!   to hand FIRST, then place the [Ver.4] face down from the remaining revealed cards — a single card
//!   carrying BOTH [DM] and [Ver.4] must be added to hand, it can't be diverted to the face-down pile).
//! - effect[1] inherited `[When Attacking][Once Per Turn]`: suspend 1 opponent Digimon (mandatory pick,
//!   no candidate ⇒ no prompt) — `ActiveAt::Inherited`, `once_per_turn`, `Op::Suspend` (EX6-032 template).

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex9_035::GROUP_VERX_CARD;

use crate::decision::prompt::catalog::ex9_035::SUSPEND_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    reveal_add_dm_place_verx(
        ctx,
        &crate::card_query::catalog::ex9_035::TRAIT_EXACT_1,
        &GROUP_VERX_CARD,
        &crate::card_query::catalog::ex9_035::TRAIT_EXACT_2,
    )
}

/// Inherited `[When Attacking][Once Per Turn]`: suspend 1 of your opponent's Digimon.
fn inherited_suspend(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Suspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-035",
    name: "パルモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[DM] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::VEGETATION,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_4,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Suspend 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体をレストさせる。",
                "【攻擊時】［每回合1次］使對方1隻數碼寶貝休息。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with the [DM] trait to the hand and place 1 card with the [Ver.4] trait face down as the bottom digivolution card of any of your Digimon with the [DM] trait. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「DM」を持つカード1枚を手札に加え、特徴に「Ver.4」を持つカード1枚を特徴に「DM」を持つ自分のデジモンの進化元の下に裏向きで置く。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「DM」特徵的卡片加入手牌、1張擁有「Ver.4」特徵的卡片背面朝上放置在我方擁有「DM」特徵的數碼寶貝進化元下面。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“DM”特征的卡牌加入手牌，1张拥有“Ver.4”特征的卡牌正面朝下置于我方1只拥有“DM”特征的数码宝贝进化源最下方。剩余的卡牌放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DM_CARD: CardDef = CardDef {
        number: "T-DM",
        name: "Dmmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static VER4: CardDef = CardDef {
        number: "T-VER4",
        name: "Ver4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VER_4],
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 top so Palmon's INHERITED [When Attacking] is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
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
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: playing Palmon (itself a [DM] host) adds the [DM] card to hand and places the
    // [Ver.4] card face down under a [DM] Digimon; the vanilla returns to the deck bottom.
    #[test]
    fn on_play_adds_dm_places_ver4_facedown() {
        let reg = Registry::new(vec![&CARD, &DM_CARD, &VER4, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX9-035".into()];
        // Deck top→down: DM (offset 0), Ver4 (offset 1), vanilla (offset 2 = deck front).
        g.players[0].deck = vec!["T-VAN".into(), "T-VER4".into(), "T-DM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseGrouped { combos, .. } => {
                    assert!(
                        !combos.is_empty(),
                        "a complete hand/place/host selection exists"
                    );
                    e.answer_choice(Answer::Indices(combos[0].clone()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DM"),
            "[DM] card added to hand"
        );
        let palmon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-035"))
            .expect("Palmon on field");
        assert_eq!(
            palmon.facedown_digivolution().len(),
            1,
            "[Ver.4] placed face down under the [DM] Digimon"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-VAN"),
            "the rest returned to the deck"
        );
    }

    // Inherited [When Attacking]: suspend 1 of the opponent's Digimon.
    #[test]
    fn inherited_when_attacking_suspends_opp() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle = vec![inst(1, &["EX9-035", "T-TOP"])]; // Palmon under a Lv.4 top
        g.players[1].battle = vec![inst(10, &["T-FOE"])];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("foe present")
                .suspended,
            "the opponent's Digimon was suspended"
        );
    }
}
