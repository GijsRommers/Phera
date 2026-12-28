<?php
namespace Training\Theme;

require_once __DIR__ . '/functions.php';

class Post
{
    var $id;
    var $title = '';
    var $content;
    var $meta = array();

    function __construct($row)
    {
        foreach ($row as $name => $value) {
            $this->$name = $value;
        }
    }

    function date($format = '')
    {
        return date($format ? $format : option('date'), $this->meta['time'][0]);
    }
}

$posts = array();
for ($i = 1; $i <= 6; $i++) {
    $posts[] = new Post(array(
        'id' => $i,
        'title' => " post & answer no. $i ",
        'content' => "\"Quoted\" words number $i -- it's here...\nA second line, 10 x 20 (c)\n\nAnother paragraph with <a href=\"https://example.org/?a=1&b=$i\" onclick=\"run()\">a link</a>, <script>run()</script><code>\"code\" -- $i</code>.\n\n[note by=\"An & Co\"]Loud 'words'[/note] since [year].",
        'meta' => array('time' => array(1790000000 + $i * 86400), 'tags' => serialize(array('php', "tag $i"))),
    ));
}
$comments = array();
foreach (range(1, 12) as $id) {
    $comments[] = array('id' => $id, 'parent' => (int) ($id / 3), 'name' => "Reader <$id>");
}
$widgets = array('recent' => function () use ($posts) {
    echo '<ul>';
    foreach (array_slice($posts, -3) as $post) {
        printf('<li><a href="?p=%d">%s</a></li>', $post->id, change('title', $post->title));
    }
    echo '</ul>';
});
ob_start();
include __DIR__ . '/page.php';
$page = ob_get_contents();
ob_end_clean();
if (!headers_sent()) {
    header('Content-Type: text/html; charset=UTF-8');
    header('Last-Modified: ' . gmdate('D, d M Y H:i:s', $posts[0]->meta['time'][0]) . ' GMT');
}
echo preg_replace('/>\s+</', ">\n<", $page);
