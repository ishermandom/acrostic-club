class Index {
    constructor(index) {
        this.div = document.createElement("p");
        for (const p of index.links) {
            let a = document.createElement("a");
            a.href = "./puzzle.html?puzzle=" + encodeURIComponent(p.url);
            let t = document.createTextNode(`${p.index}. ${p.sample_clue}`);
            a.appendChild(t);
            this.div.appendChild(a);
            this.div.appendChild(document.createElement("br"));
        }
    }
}

async function load_index(url) {
    var data = await fetch(url);
    var index = await data.json();
    index = new Index(index);
    document.getElementById("contents").appendChild(index.div);
}

async function main() {
    const params = new URLSearchParams(window.location.search);
    await load_index(params.get("index") || "./puzzles.json");
}

window.onload = main;
