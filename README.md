GRANV - **GR**aph **AN**alysis and **V**isualisation tool


Granv is inspired by [Graphviz](https://graphviz.org/), but tries to be more modern,
give more control over visual aspects and make better use of modern hardware.
Granv is written in Rust, provides single binary supporting wide range of commands
helping you with graph and other complex datastructure-related tasks.
It targets SVG 2 specification and makes use of powerfull [Graphite](https://graphite.art/) rendering engine.

It can load Graphviz files, though only a small subset of features is currently supported.

# COMMANDS:

* tree - operate on trees
    * tree-dir - specialized variant for directory trees
* inspect
    * fonts - show list of detected fonts


# TREE OPERATIONS::


* load directory <path> - scan directory content, will provide `type` (file|directory)  and `size` properties

* load file --format <format> <path> - load data from file, where format can be:

 - tree: file with output of linux `tree` command
 - graphviz: graphviz file. It must be a tree.


* load sql --database postgres|mysql|sqlite|duckdb --query <query> - load data from sql database
* filter-nodes <condition> - sql-like filtering of nodes you want to include or exclude. Useful if you do not want or can not modify original file, but want to load only part of the data.
* layout <layout> - generate visualisation using specific layout. Available layouts:

 - directories: render tree like file managers show directories, top-to-bottom, left-aligned
 - radial: render radial-style circular tree with root node starting in the middle of the image 
 - treemap
 - flamegraph



# GRAPH OPERATIONS:


* load file <filename> - load data from file
* load sql --database postgres|mysql|sqlite|duckdb --query <query> - load data from sql database
* load cypher --database neo4j --query <query> - load data from source supporting cypher query
* filter-nodes <condition>, filter-edges <condition> - sql-like filtering of nodes or edges you want to include or exclude. Useful if you do not want or can not modify original file, but want to load only part of the data.
  for example `node.type = "book" OR node.type = "author"`
* clusters --format text|graphviz - show list of graph clusters
* layout <layout> - generate visualisation using specific layout.

Note that commands can be chained using circle • character (Unicode U+2022), for example:
`gran load file example.dot \
 • filter-nodes 'node.type = "book" \
 • filter-edges 'edge.color = "red" \
 • layout 2d.dot 
'


# TODO:

- [] support other graph formats
- [] load data from relational databases (mysql, postgres, sqlite, duckdb)
- [] load data from graph databases (neo4j, relatedb)
- [] support more layouts (2d and 3d)
- [] use GPU
- [] graph - operate on graphs
- [] json - operate on json
- [] map - (use maps from https://mapsvg.com)
- [] add scripts for rendering system info (pstree, lshw, cgroups) as trees


# Reading materials:

[Graph Drawing - Isabel F. Cruz](https://cs.brown.edu/people/rtamassi/papers/gd-tutorial/gd-constraints.pdf)
[Trees and Graphs -Pat Hanrahan](https://graphics.stanford.edu/courses/cs448b-02-winter/lectures/treesgraphs/tree.graph.pdf)
[Tree drawing algorithms - Adrian Rusu](https://cs.brown.edu/people/rtamassi/gdhandbook/chapters/trees.pdf)

