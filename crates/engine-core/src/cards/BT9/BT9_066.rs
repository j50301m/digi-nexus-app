//! BT9-066 Alphamon（アルファモン） — Black Digimon, Lv.6, DP 11000, play cost 12, Mega, [Holy Warrior]/[Royal
//! Knight]/[X-Antibody], Vaccine.
//! Digivolve: Black Lv.5: Cost 3.
//! Effect: [When Digivolving] Place 1 card with [X Antibody] in its traits from your trash under this
//!         Digimon as its bottom digivolution card.
//!         [Your Turn][Once Per Turn] When an effect places a digivolution card under this Digimon,
//!         ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of your
//!         opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you
//!         can't trash any more cards.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_066::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt9_066::PLACE_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Mandatory labeled pick of which [X-Antibody]-trait trash card to place under (bottom). The
    // filtered zone pick presents only X-Antibody cards and returns FULL-trash indices; an empty
    // candidate set forces an empty result (no prompt) → the box does nothing.
    let chosen = ctx.pick_zone_cards_prompt(
        p,
        CardZone::Trash,
        CardFilter::any().with_trait(&crate::card_query::catalog::bt9_066::TRAIT_EXACT_1),
        1,
        1,
        &PLACE_PICK,
    )?;
    let Some(&idx) = chosen.first() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Choose,
        player: p,
        host,
        indices: vec![idx],
        below_top: false, // §4-4-2 BOTTOM digivolution card
    }]))
}

fn on_under_placed(ctx: &Ctx) -> RunResult {
    let Event::UnderPlaced { host, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The active turn and the placing effect's controller are independent.
    if Some(host) != ctx.self_iid.clone() || ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if let Some(victim) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: victim,
            max: 1,
        }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT9-066",
    name: "アルファモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Place 1 card with [X Antibody] in its traits from your trash under this Digimon as its bottom digivolution card.",
                "【進化時】自分のトラッシュから、特徴に「X抗体」を持つカード1枚をこのデジモンの進化元の下に置く。",
                "【進化時】從我方廢卡區中，將1張擁有「X抗體」特徵的卡片放置在此數碼寶貝的進化元下面。",
                "【进化时】从我方的废弃区中，将1张拥有“X抗体”特征的卡牌置于此数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect places a digivolution card under this Digimon, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.)",
                "【自分のターン】[ターンに1回]効果でこのデジモンの進化元が増えたとき、相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）。",
                "【我方回合】［每回合1次］因效果增加此數碼寶貝的進化元時，將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。",
                "【我方的回合】[每回合1次]当此数码宝贝的进化源因效果而增加时，将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_under_placed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    // An [X-Antibody]-trait card sitting in the trash (placed under on digivolve).
    static XAB: CardDef = CardDef {
        number: "T-XAB",
        name: "Xabmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // An opponent Digimon WITH a digivolution card (so ＜De-Digivolve 1＞ has something to trash).
    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The stack is `[OPP_TOP(under), OPP_UNDER(top)]` (Vec tail = the active top); §16-12 only peels a
    // Lv.4+ top, so OPP_UNDER (the peeled top) is Lv.5 over the Lv.4 form below it.
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OUND",
        name: "OppUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] places an X-Antibody from trash under Alphamon, which fires the
    // [Your Turn][OPT] WhenUnderPlaced observer → ＜De-Digivolve 1＞ on the opponent (M2 self-loop).
    #[test]
    fn digivolve_places_from_trash_then_self_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC, &XAB, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT9-066".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-XAB".into()];
        // Opponent Digimon with one digivolution card under it (so De-Digivolve trashes a card).
        g.players[1].battle.push(inst(10, &["T-OTOP", "T-OUND"]));
        let mut e = Engine::new(g, &reg);
        // Digivolve Alphamon onto the source for cost 3.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Pick 1: which X-Antibody trash card to place under (sole candidate, trash idx 0).
        assert_eq!(r, StepResult::AwaitDecision, "place pick");
        r = e.answer_choice(Answer::Indices(vec![0]));
        // Pick 2: the observer fired → ＜De-Digivolve 1＞ which opponent Digimon (iid 10).
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "de-digivolve pick (observer fired)"
        );
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The X-Antibody card is now the bottom digivolution card under Alphamon (iid 1).
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack_bottom(),
            Some(&"T-XAB".to_string()),
            "X-Antibody placed at the bottom"
        );
        // The opponent's Digimon was de-digivolved: its under-card was trashed (stack now just top).
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-OTOP".to_string()],
            "opponent ＜De-Digivolve 1＞'d (lost its under-card)"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OUND".to_string()),
            "the de-digivolved card hit the opp trash"
        );
    }

    // No X-Antibody card in the trash → the [When Digivolving] box does nothing, so no observer.
    #[test]
    fn digivolve_with_no_x_in_trash_does_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_TOP, &OPP_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT9-066".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(inst(10, &["T-OTOP", "T-OUND"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle,
            "no X-Antibody in trash → no place, no observer"
        );
        let c = e.committed();
        let opp = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            opp.stack().len(),
            2,
            "opponent untouched (observer never fired)"
        );
    }
}
