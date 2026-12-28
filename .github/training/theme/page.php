<?php namespace Training\Theme; ?>
<!DOCTYPE html>
<html>
<head><title><?php echo escape('Journal | ' . count($posts) . ' posts'); ?></title></head>
<body class="<?php echo implode(' ', array('home', 'columns-' . option('columns'))); ?>">
<?php if (count($posts)) : $n = 0; foreach ($posts as $post) : $n++; ?>
  <article id="post-<?php echo $post->id; ?>" class="<?php echo escape(implode(' ', change('classes', array('Post', 'post'), $post))); ?>">
    <h2><?php echo change('title', $post->title); ?></h2>
    <time><?php echo $post->date(); ?></time>
    <?php echo change('content', $post->content); ?>
    <p><?php $tags = unserialize($post->meta['tags']); foreach ($tags as $tag) { echo '#', str_replace(' ', '-', $tag), ' '; } ?></p>
  </article>
<?php if ($n % 2 == 0) : ?>
  <hr />
<?php endif; endforeach; else : ?>
  <p>Nothing here.</p>
<?php endif; ?>
<ul>
<?php echo tree($comments); ?>
</ul>
<?php foreach ($widgets as $name => $widget) : ?>
<aside id="<?php echo $name; ?>"><?php call_user_func($widget); ?></aside>
<?php endforeach; ?>
</body>
</html>
